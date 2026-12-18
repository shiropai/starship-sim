#!/usr/bin/env python3
"""C126 part 1 (D-20): Starbase launch-site terrain from Copernicus DEM GLO-30.

Appearance only. Spec §16.9 C126 note (e): the terrain is never a physics
input (not for trajectories, not for thermal analysis).

Steps (all inputs are the pinned files of data/reference/c126/datasets.yaml,
fetched and SHA-256 checked by tools/c126_fetch.py into a cache outside git):
  1. Read the two GLO-30 tiles that hold the pad (N25 and N26 at W098: the pad
     is 14 rows below the N25 tile's top edge) with tools/c126_geotiff.py, which
     takes the georeference from each file's own tags (ModelTiepoint,
     ModelPixelScale, GTRasterTypeGeoKey).
  2. Cut a (2K+1) x (2K+1) window centred on the pixel nearest to the C96 pad
     coordinate (data/vehicle.yaml launch_site, FAA OE/AAA 2021-ASW-4185-OE),
     joining the tiles by their own georeference, and the same window of the
     water body mask (WBM).
  3. Heights stay as delivered: orthometric heights on the EGM2008 geoid (tile
     metadata gml:VerticalDatum EPSG::1027 "EGM2008 geoid"). They are turned
     into WGS84 ellipsoid heights h = H + N (spec C126 note (a)) with N from
     the NGA EGM2008 2.5' undulation grid as converted to GeoTIFF by PROJ
     (us_nga_egm08_25.tif, public domain), interpolated bilinearly.
  4. Structure mask (spec C126 note (b)): pixels within MASK_RADIUS_M of the
     pad are set to the median of the land pixels (WBM = 0) in the ring
     MASK_RADIUS_M .. MASK_RADIUS_M + RING_WIDTH_M. The DSM was acquired
     2011-08-21 .. 2013-04-06 (tile metadata), before the pad was built, so the
     pad geometry comes only from the C120-C123 models and the mask only clears
     room for them.

Usage:
  python3 tools/c126_terrain.py [--cache ~/.cache/starship-sim/c126] [--egm2008-grid FILE]
Writes data/reference/c126/glo30_starbase_*.tif and glo30_starbase.json.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c126_geotiff import GeoTiff, write_geotiff, PIXEL_IS_POINT  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "data", "reference", "c126")

HALF = 80  # window half-width in pixels: 161 x 161 px, about 4.9 km N-S by 4.5 km E-W
# 【非正規】 mask radius: the C120-C123 pad models (production side, not merged)
# give no footprint yet. 300 m covers Pad 1 and the FCC site point used for Pad 2
# (63 m north). The production side replaces it with the model footprint.
MASK_RADIUS_M = 300.0
RING_WIDTH_M = 90.0  # 【推導】 three GLO-30 pixels, enough land pixels for a median


def sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for b in iter(lambda: fh.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def pad_coordinate() -> tuple[float, float]:
    text = open(os.path.join(ROOT, "data", "vehicle.yaml"), encoding="utf8").read()
    def grab(key: str) -> float:
        m = re.search(rf"^  {key}:\n    value: (-?[0-9.]+)", text, re.M)
        if not m:
            raise SystemExit(f"data/vehicle.yaml: launch_site.{key} not found")
        return float(m.group(1))
    return grab("starbase_longitude"), grab("starbase_latitude")


def metres_per_degree(lat_deg: float, a: float, inv_f: float) -> tuple[float, float]:
    """Meridian and parallel arc length per degree on the WGS84 ellipsoid."""
    f = 1.0 / inv_f
    e2 = f * (2.0 - f)
    s = math.sin(math.radians(lat_deg))
    w = math.sqrt(1.0 - e2 * s * s)
    m = a * (1.0 - e2) / (w ** 3)
    n = a / w
    return math.radians(1.0) * m, math.radians(1.0) * n * math.cos(math.radians(lat_deg))


def mosaic_window(tiles: list[GeoTiff], lon: float, lat: float, half: int):
    """Window of (2 half + 1)^2 pixel centres around (lon, lat), from several
    tiles of the same grid, each pixel taken from the tile that holds it."""
    ref = tiles[0]
    sx, sy = ref.scale[0], ref.scale[1]
    for t in tiles:
        if (t.scale[0], t.scale[1], t.raster_type) != (sx, sy, ref.raster_type):
            raise SystemExit("tiles are not on one grid")
    # Centre pixel in the first tile's frame (may lie outside it).
    r0, c0 = ref.nearest_pixel(lon, lat)
    rows = []
    for dr in range(-half, half + 1):
        row = []
        for dc in range(-half, half + 1):
            plon, plat = ref.pixel_centre(r0 + dr, c0 + dc)
            val = None
            for t in tiles:
                r, c = t.nearest_pixel(plon, plat)
                if 0 <= r < t.height and 0 <= c < t.width:
                    qlon, qlat = t.pixel_centre(r, c)
                    if abs(qlon - plon) > 1e-3 * sx or abs(qlat - plat) > 1e-3 * sy:
                        raise SystemExit("tile grids do not coincide")
                    val = (t, r, c)
                    break
            if val is None:
                raise SystemExit("window leaves the given tiles")
            row.append(val)
        rows.append(row)
    corner_lon, corner_lat = ref.pixel_centre(r0 - half, c0 - half)
    return rows, (corner_lon, corner_lat), (r0, c0)


def read_cells(cells) -> list[list]:
    return [[t.read_window(r, c, 1, 1)[0][0] for t, r, c in row] for row in cells]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", default=os.path.expanduser("~/.cache/starship-sim/c126"))
    ap.add_argument("--egm2008-grid", default=None, help="default: <cache>/us_nga_egm08_25.tif")
    args = ap.parse_args()

    if args.egm2008_grid is None:
        args.egm2008_grid = os.path.join(args.cache, "us_nga_egm08_25.tif")
    lon, lat = pad_coordinate()
    names = ["N26", "N25"]
    dem_paths = [os.path.join(args.cache, f"Copernicus_DSM_COG_10_{n}_00_W098_00_DEM.tif") for n in names]
    wbm_paths = [os.path.join(args.cache, f"Copernicus_DSM_COG_10_{n}_00_W098_00_WBM.tif") for n in names]
    dems = [GeoTiff(p) for p in dem_paths]
    wbms = [GeoTiff(p) for p in wbm_paths]
    cells, corner, centre = mosaic_window(dems, lon, lat, HALF)
    heights = read_cells(cells)
    wcells, wcorner, _ = mosaic_window(wbms, lon, lat, HALF)
    if wcorner != corner:
        raise SystemExit("DEM and WBM grids differ")
    water = read_cells(wcells)

    sx, sy = dems[0].scale[0], dems[0].scale[1]
    rt = dems[0].raster_type
    if rt != PIXEL_IS_POINT:
        raise SystemExit("expected PixelIsPoint tiles; the window corner below assumes it")
    tie = (0.0, 0.0, 0.0, corner[0], corner[1], 0.0)
    scale = (sx, sy, 0.0)
    n = 2 * HALF + 1

    # EGM2008 geoid undulation N at every pixel centre (bilinear in the grid),
    # ellipsoid height h = H + N. Ocean pixels (WBM = 1) carry H = 0 in GLO-30
    # (bucket readme: ocean areas "can assume height values equal to zero"), so
    # there h = N, the geoid as a stand-in for the mean sea surface (appearance).
    egm = GeoTiff(args.egm2008_grid)
    lons = [dems[0].pixel_centre(0, centre[1] + dc)[0] for dc in range(-HALF, HALF + 1)]
    lats = [dems[0].pixel_centre(centre[0] + dr, 0)[1] for dr in range(-HALF, HALF + 1)]
    undulation = [[egm.bilinear(lons[c], lats[r]) for c in range(n)] for r in range(n)]
    ellipsoid = [[heights[r][c] + undulation[r][c] for c in range(n)] for r in range(n)]
    n_pad = egm.bilinear(lon, lat)
    # The EGM2008 grid nodes that the window's interpolation touches, committed
    # so the test can recompute N independently of this tool (public domain).
    rows_f = [egm.fractional_pixel(lons[0], la)[0] for la in (lats[0], lats[-1])]
    cols_f = [egm.fractional_pixel(lo, lats[0])[1] for lo in (lons[0], lons[-1])]
    er0, er1 = int(min(rows_f) // 1), int(max(rows_f) // 1) + 1
    ec0, ec1 = int(min(cols_f) // 1), int(max(cols_f) // 1) + 1
    excerpt_values = egm.read_window(er0, ec0, er1 - er0 + 1, ec1 - ec0 + 1)
    elon, elat = egm.pixel_centre(er0, ec0)
    egm_excerpt = {
        "source": "us_nga_egm08_25.tif (datasets.yaml egm2008_grid), float32 values as stored",
        "raster_type": egm.raster_type,
        "first_node_lon_deg": elon,
        "first_node_lat_deg": elat,
        "node_spacing_deg": [egm.scale[0], egm.scale[1]],
        "grid_row0": er0,
        "grid_col0": ec0,
        "values_m": excerpt_values,
    }

    # Structure mask and flattening (on ellipsoid heights).
    # Ellipsoid a and 1/f as declared by the source tiles (GeoKeys 2057, 2059),
    # used only to turn pixel offsets into metres for the mask radius.
    a, inv_f = dems[0].geokeys[2057], dems[0].geokeys[2059]
    my, mx = metres_per_degree(lat, a, inv_f)
    def dist(r: int, c: int) -> float:
        return math.hypot((r - HALF) * sy * my, (c - HALF) * sx * mx)
    ring = [ellipsoid[r][c] for r in range(n) for c in range(n)
            if MASK_RADIUS_M <= dist(r, c) < MASK_RADIUS_M + RING_WIDTH_M and water[r][c] == 0]
    flat = statistics.median(ring)
    mask = [[1 if dist(r, c) < MASK_RADIUS_M else 0 for c in range(n)] for r in range(n)]
    masked = [[flat if mask[r][c] else ellipsoid[r][c] for c in range(n)] for r in range(n)]

    os.makedirs(OUT, exist_ok=True)
    common = dict(scale=scale, tiepoint=tie, raster_type=rt, ellipsoid=(a, inv_f))
    notice = ("produced using Copernicus WorldDEM-30 (c) DLR e.V. 2010-2014 and (c) Airbus "
              "Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European "
              "Union and ESA; all rights reserved")
    files = {
        "dem_egm2008": ("glo30_starbase_dem_egm2008.tif", heights, "f",
                        "Copernicus DEM GLO-30 heights (m, EGM2008 geoid), Starbase window, as delivered. " + notice),
        "wbm": ("glo30_starbase_wbm.tif", water, "B",
                "Copernicus DEM GLO-30 water body mask (0 land, 1 ocean, 2 lake, 3 river), Starbase window. " + notice),
        "mask": ("glo30_starbase_structure_mask.tif", mask, "B",
                 "C126 structure mask (1 = flattened for the C120-C123 pad models)"),
        "dem_wgs84_masked": ("glo30_starbase_dem_wgs84_masked.tif", masked, "f",
                             "C126 terrain: WGS84 ellipsoid heights (m) = GLO-30 + EGM2008 undulation, "
                             "structure mask flattened. Appearance only. " + notice),
    }
    out_meta = {}
    for key, (fname, rows, sample, desc) in files.items():
        path = os.path.join(OUT, fname)
        write_geotiff(path, rows, sample=sample, description=desc, **common)
        out_meta[key] = {"file": f"data/reference/c126/{fname}", "sha256": sha256(path),
                         "bytes": os.path.getsize(path)}

    land = [heights[r][c] for r in range(n) for c in range(n) if water[r][c] == 0]
    meta = {
        "note": "Written by tools/c126_terrain.py. Appearance only (spec C126 note (e)).",
        "inputs": {os.path.basename(p): sha256(p) for p in dem_paths + wbm_paths + [args.egm2008_grid]},
        "pad_lon_deg": lon,
        "pad_lat_deg": lat,
        "pad_source": "data/vehicle.yaml launch_site.starbase_longitude / starbase_latitude (C96)",
        "window_pixels": n,
        "pad_pixel_row": HALF,
        "pad_pixel_col": HALF,
        "pad_pixel_in_n25_tile": {"row": centre[0] - 3600, "col": centre[1]},
        "pad_pixel_in_n26_tile": {"row": centre[0], "col": centre[1]},
        "source_tiles": [{"file": os.path.basename(p), "tiepoint": list(t.tiepoint),
                          "pixel_scale": list(t.scale), "raster_type": t.raster_type,
                          "width": t.width, "height": t.height}
                         for p, t in zip(dem_paths, dems)],
        "tiepoint": list(tie),
        "pixel_scale": list(scale),
        "raster_type": rt,
        "ellipsoid": {"a_m": a, "inv_f": inv_f, "source": "GLO-30 tile GeoKeys 2057 and 2059, copied into the outputs"},
        "vertical_datum": "EGM2008 geoid (EPSG:3855), heights as delivered",
        "ellipsoid_heights": "h = H + N, N bilinear in us_nga_egm08_25.tif (datasets.yaml egm2008_grid)",
        "egm2008_excerpt": egm_excerpt,
        "undulation_at_pad_m": n_pad,
        "undulation_window_min_m": min(map(min, undulation)),
        "undulation_window_max_m": max(map(max, undulation)),
        "mask": {"radius_m": MASK_RADIUS_M, "ring_width_m": RING_WIDTH_M,
                 "flat_height_m": flat, "ring_pixels": len(ring),
                 "masked_pixels": sum(map(sum, mask)),
                 "metres_per_degree": [my, mx]},
        "stats": {"land_pixels": len(land), "ocean_pixels": sum(1 for r in water for v in r if v == 1),
                  "land_min_m": min(land), "land_max_m": max(land)},
        "outputs": out_meta,
    }
    with open(os.path.join(OUT, "glo30_starbase.json"), "w", encoding="utf8") as fh:
        json.dump(meta, fh, indent=2, ensure_ascii=False)
        fh.write("\n")
    print(json.dumps(meta, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
