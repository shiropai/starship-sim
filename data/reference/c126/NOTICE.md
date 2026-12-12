# C126 terrain files: source notices

The files `glo30_starbase_dem_egm2008.tif`, `glo30_starbase_wbm.tif` and
`glo30_starbase_dem_wgs84_masked.tif` in this folder are small windows around
the Starbase launch site cut from the Copernicus DEM GLO-30 by
`tools/c126_terrain.py`. The last one is modified (EGM2008 undulation added,
structure area flattened). They are for the simulator's look only, not a
physics input (spec §16.9 C126 note (e)).

Notices required by the Licence for Copernicus DEM instance COP-DEM-GLO-30-F
(Licence for the use of the Copernicus WorldDEM-30), Article 6, shipped as
`INFO/eula_F.pdf` with each tile:

- Source, Article 6(a): © DLR e.V. 2010-2014 and © Airbus Defence and Space
  GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all
  rights reserved.
- Modified data, Article 6(b): "produced using Copernicus WorldDEM-30 © DLR
  e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under
  COPERNICUS by the European Union and ESA; all rights reserved".
- Liability, Article 6(c): "The organisations in charge of the Copernicus
  programme by law or by delegation do not incur any liability for any use of
  the Copernicus WorldDEM-30".
- Article 6(d): this project is not endorsed by Airbus Defence and Space GmbH,
  the Licensor or any entity in charge of the Copernicus programme.
- Article 6(e): anyone who redistributes these files is bound by the same
  obligations.

Citation (AWS registry): Copernicus Digital Elevation Model (DEM) was accessed
on 2026-12-12 from https://registry.opendata.aws/copernicus-dem

The EGM2008 undulations come from `us_nga_egm08_25.tif` (PROJ-data, "Derived
from work by NGA. Public Domain").
