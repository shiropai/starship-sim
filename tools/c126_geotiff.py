#!/usr/bin/env python3
"""Minimal GeoTIFF reader and writer for C126 (D-20), standard library only.

Reads the Copernicus DEM GLO-30 Cloud Optimized GeoTIFFs as published in the
AWS bucket copernicus-dem-30m: little-endian classic TIFF, tiled, DEFLATE
(compression 8) with the floating-point predictor (317 = 3, Adobe TIFF
Technical Note 3), float32 heights; and the uint8 water body mask (WBM).

The georeference is taken only from the file's own tags, never typed in:
  33550 ModelPixelScaleTag  (sx, sy, sz)
  33922 ModelTiepointTag    (i, j, k, x, y, z)
  34735 GeoKeyDirectoryTag  key 1025 GTRasterTypeGeoKey
        1 = RasterPixelIsArea  (tie point is the pixel corner)
        2 = RasterPixelIsPoint (tie point is the pixel centre)
Reference: GeoTIFF Format Specification rev. 1.0 (Ritter and Ruth, 1995),
section 2.5.2.2 and 6.3.1.2; OGC GeoTIFF Standard 1.1 (OGC 19-008r4, 2019),
requirement class "RasterTypeGeoKey".

pixel_centre(row, col) returns the longitude and latitude of the centre of a
pixel for either convention, which is what the alignment test needs.
"""
from __future__ import annotations

import struct
import zlib

TYPE_SIZE = {1: 1, 2: 1, 3: 2, 4: 4, 5: 8, 6: 1, 7: 1, 8: 2, 9: 4, 11: 4, 12: 8, 16: 8}
TYPE_FMT = {1: "B", 3: "H", 4: "I", 8: "h", 9: "i", 11: "f", 12: "d", 16: "Q"}

PIXEL_IS_AREA = 1
PIXEL_IS_POINT = 2


class GeoTiff:
    def __init__(self, path: str):
        self.path = path
        with open(path, "rb") as fh:
            self.buf = fh.read()
        if self.buf[:4] != b"II*\x00":
            raise ValueError(f"{path}: only little-endian classic TIFF is supported")
        ifd = struct.unpack_from("<I", self.buf, 4)[0]
        count = struct.unpack_from("<H", self.buf, ifd)[0]
        self.tags: dict[int, tuple] = {}
        for k in range(count):
            tag, typ, n, val = struct.unpack_from("<HHII", self.buf, ifd + 2 + 12 * k)
            size = TYPE_SIZE[typ] * n
            pos = ifd + 2 + 12 * k + 8 if size <= 4 else val
            raw = self.buf[pos : pos + size]
            if typ == 2:
                self.tags[tag] = (raw.rstrip(b"\x00").decode("ascii"),)
            else:
                self.tags[tag] = struct.unpack("<" + TYPE_FMT[typ] * n, raw)
        self.width = self.tags[256][0]
        self.height = self.tags[257][0]
        self.bits = self.tags[258][0]
        self.compression = self.tags.get(259, (1,))[0]
        self.predictor = self.tags.get(317, (1,))[0]
        self.sample_format = self.tags.get(339, (1,))[0]
        if self.tags.get(277, (1,))[0] != 1:
            raise ValueError("only single-band rasters are supported")
        self.scale = self.tags[33550]
        self.tiepoint = self.tags[33922]
        self.geokeys = self._geokeys()
        self.raster_type = self.geokeys.get(1025, PIXEL_IS_AREA)
        self.nodata = self.tags.get(42113, (None,))[0]
        self._tile_cache: dict[int, list] = {}

    def _geokeys(self) -> dict[int, int]:
        d = self.tags[34735]
        keys = {}
        for k in range(d[3]):
            key, loc, cnt, val = d[4 + 4 * k : 8 + 4 * k]
            if loc == 0:
                keys[key] = val
            elif loc == 34736:  # GeoDoubleParamsTag, e.g. 2057 a, 2059 1/f
                keys[key] = self.tags[34736][val]
        return keys

    # -- georeference -------------------------------------------------------
    def pixel_centre(self, row: float, col: float) -> tuple[float, float]:
        """Longitude, latitude (deg) of the centre of pixel (row, col)."""
        i0, j0, _, x0, y0, _ = self.tiepoint
        sx, sy, _ = self.scale
        half = 0.5 if self.raster_type == PIXEL_IS_AREA else 0.0
        lon = x0 + (col + half - i0) * sx
        lat = y0 - (row + half - j0) * sy
        return lon, lat

    def nearest_pixel(self, lon: float, lat: float) -> tuple[int, int]:
        i0, j0, _, x0, y0, _ = self.tiepoint
        sx, sy, _ = self.scale
        half = 0.5 if self.raster_type == PIXEL_IS_AREA else 0.0
        col = (lon - x0) / sx + i0 - half
        row = (y0 - lat) / sy + j0 - half
        return int(round(row)), int(round(col))

    def fractional_pixel(self, lon: float, lat: float) -> tuple[float, float]:
        """(row, col) in pixel-centre units: integer values are pixel centres."""
        i0, j0, _, x0, y0, _ = self.tiepoint
        sx, sy, _ = self.scale
        half = 0.5 if self.raster_type == PIXEL_IS_AREA else 0.0
        return (y0 - lat) / sy + j0 - half, (lon - x0) / sx + i0 - half

    def bilinear(self, lon: float, lat: float) -> float:
        """Bilinear interpolation between the four surrounding pixel centres."""
        fr, fc = self.fractional_pixel(lon, lat)
        r, c = int(fr // 1), int(fc // 1)
        tr, tc = fr - r, fc - c
        w = self.read_window(r, c, 2, 2)
        return ((1 - tr) * ((1 - tc) * w[0][0] + tc * w[0][1])
                + tr * ((1 - tc) * w[1][0] + tc * w[1][1]))

    # -- pixels -------------------------------------------------------------
    def _bytes_per_sample(self) -> int:
        return self.bits // 8

    def _sample_fmt(self) -> str:
        if self.sample_format == 3 and self.bits == 32:
            return "f"
        if self.sample_format in (1,) and self.bits == 8:
            return "B"
        if self.sample_format == 1 and self.bits == 16:
            return "H"
        if self.sample_format == 2 and self.bits == 16:
            return "h"
        raise ValueError(f"unsupported sample format {self.sample_format}/{self.bits}")

    def _decode_block(self, data: bytes, w: int, h: int) -> list:
        if self.compression == 8 or self.compression == 32946:
            data = zlib.decompress(data)
        elif self.compression != 1:
            raise ValueError(f"unsupported compression {self.compression}")
        bps = self._bytes_per_sample()
        fmt = self._sample_fmt()
        out = []
        if self.predictor == 3:
            # Adobe Technical Note 3: per row, undo the byte-wise horizontal
            # difference, then the bytes of each sample are stored as planes,
            # most significant byte first.
            rowlen = w * bps
            for r in range(h):
                row = bytearray(data[r * rowlen : (r + 1) * rowlen])
                for k in range(1, rowlen):
                    row[k] = (row[k] + row[k - 1]) & 0xFF
                planes = [row[p * w : (p + 1) * w] for p in range(bps)]
                be = bytearray(rowlen)
                for p in range(bps):
                    be[p::bps] = planes[p]
                out.extend(struct.unpack(">" + fmt * w, bytes(be)))
            return out
        vals = list(struct.unpack("<" + fmt * (w * h), data[: w * h * bps]))
        if self.predictor == 2:
            for r in range(h):
                for c in range(1, w):
                    vals[r * w + c] = (vals[r * w + c] + vals[r * w + c - 1]) & ((1 << self.bits) - 1)
        return vals

    def read_window(self, row0: int, col0: int, nrows: int, ncols: int) -> list[list]:
        """Rows [row0, row0+nrows) and columns [col0, col0+ncols)."""
        if row0 < 0 or col0 < 0 or row0 + nrows > self.height or col0 + ncols > self.width:
            raise ValueError("window outside raster")
        out = [[None] * ncols for _ in range(nrows)]
        if 322 in self.tags:
            tw, th = self.tags[322][0], self.tags[323][0]
            offs, cnts = self.tags[324], self.tags[325]
            tiles_across = (self.width + tw - 1) // tw
            cache = self._tile_cache
            for r in range(row0, row0 + nrows):
                for c in range(col0, col0 + ncols):
                    t = (r // th) * tiles_across + (c // tw)
                    if t not in cache:
                        cache[t] = self._decode_block(self.buf[offs[t] : offs[t] + cnts[t]], tw, th)
                    out[r - row0][c - col0] = cache[t][(r % th) * tw + (c % tw)]
        else:
            rps = self.tags.get(278, (self.height,))[0]
            offs, cnts = self.tags[273], self.tags[279]
            cache = {}
            for r in range(row0, row0 + nrows):
                s = r // rps
                if s not in cache:
                    nr = min(rps, self.height - s * rps)
                    cache[s] = self._decode_block(self.buf[offs[s] : offs[s] + cnts[s]], self.width, nr)
                base = (r % rps) * self.width
                out[r - row0] = cache[s][base + col0 : base + col0 + ncols]
        return out


def write_geotiff(path: str, rows: list[list], *, sample: str, scale: tuple, tiepoint: tuple,
                  raster_type: int, epsg: int = 4326, citation: str = "WGS 84|",
                  description: str = "", nodata: str | None = None,
                  ellipsoid: tuple[float, float] | None = None) -> None:
    """Uncompressed little-endian single-strip GeoTIFF (float32 'f' or uint8 'B').
    `ellipsoid` = (a, 1/f) is written as GeogSemiMajorAxisGeoKey (2057) and
    GeogInvFlatteningGeoKey (2059) in GeoDoubleParams, as in the GLO-30 tiles."""
    h, w = len(rows), len(rows[0])
    bits, fmtcode = {"f": (32, 3), "B": (8, 1)}[sample]
    pix = b"".join(struct.pack("<" + sample * w, *r) for r in rows)
    keys = [1024, 0, 1, 2,            # GTModelTypeGeoKey = Geographic
            1025, 0, 1, raster_type,  # GTRasterTypeGeoKey
            2048, 0, 1, epsg,         # GeographicTypeGeoKey
            2049, 34737, len(citation), 0,
            2054, 0, 1, 9102]         # GeogAngularUnitsGeoKey = degree
    if ellipsoid is not None:
        keys += [2057, 34736, 1, 0, 2059, 34736, 1, 1]
    geokeys = (1, 1, 0, len(keys) // 4, *keys)
    entries = [
        (256, 3, [w]), (257, 3, [h]), (258, 3, [bits]), (259, 3, [1]), (262, 3, [1]),
        (273, 4, [0]), (277, 3, [1]), (278, 3, [h]), (279, 4, [len(pix)]), (284, 3, [1]),
        (339, 3, [fmtcode]),
        (33550, 12, list(scale)), (33922, 12, list(tiepoint)),
        (34735, 3, list(geokeys)), (34737, 2, citation),
    ]
    if ellipsoid is not None:
        entries.append((34736, 12, list(ellipsoid)))
    if description:
        entries.append((270, 2, description))
    if nodata is not None:
        entries.append((42113, 2, nodata))
    entries.sort(key=lambda e: e[0])
    ifd_off = 8
    ifd_len = 2 + 12 * len(entries) + 4
    extra = bytearray()
    extra_base = ifd_off + ifd_len
    packed_entries = []
    pix_entry_index = None
    for tag, typ, val in entries:
        if typ == 2:
            raw = val.encode("ascii") + b"\x00"
            n = len(raw)
        else:
            raw = struct.pack("<" + TYPE_FMT[typ] * len(val), *val)
            n = len(val)
        if len(raw) <= 4:
            field = raw.ljust(4, b"\x00")
        else:
            if len(extra) % 2:
                extra += b"\x00"
            field = struct.pack("<I", extra_base + len(extra))
            extra += raw
        packed_entries.append([tag, typ, n, field])
        if tag == 273:
            pix_entry_index = len(packed_entries) - 1
    pix_off = extra_base + len(extra)
    if pix_off % 2:
        extra += b"\x00"
        pix_off += 1
    packed_entries[pix_entry_index][3] = struct.pack("<I", pix_off)
    out = bytearray(b"II*\x00" + struct.pack("<I", ifd_off))
    out += struct.pack("<H", len(packed_entries))
    for tag, typ, n, field in packed_entries:
        out += struct.pack("<HHI", tag, typ, n) + field
    out += struct.pack("<I", 0)
    out += extra
    out += pix
    with open(path, "wb") as fh:
        fh.write(bytes(out))
