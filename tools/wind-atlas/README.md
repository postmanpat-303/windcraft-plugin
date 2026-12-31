# WindCraft wind averages

[Studio’s offline file](../../lab/wind-averages.json) contains 258 countries and territories and 4,545 regional choices. Each `wind` array starts with the annual mean, followed by January through December. Values are mean wind speeds in metres per second at 10 m above the surface, rounded to 0.01 m/s. They describe the climate over **2001–2020**.

## Sources and interpretation

WindCraft calculated these area averages from [NASA POWER](https://power.larc.nasa.gov/docs/referencing/), a NASA Langley Research Center project funded by the NASA Earth Science Division. The [MERRA-2 meteorological reanalysis](https://power.larc.nasa.gov/docs/methodology/data/sources_meteorology/) supplies the wind data. The [POWER archive](https://registry.opendata.aws/nasa-power/) lists [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The input is POWER v10.0.0, local solar time, [WS10M](https://nasa-power.s3.amazonaws.com/merra2/spatial/power_merra2_climatology_spatial_lst.zarr/WS10M/.zattrs).

The [grid metadata](https://nasa-power.s3.amazonaws.com/merra2/spatial/power_merra2_climatology_spatial_lst.zarr/.zattrs) specifies January 2001 through December 2020. The API’s default date label can differ. The builder checks explicit dates against both [climatology](https://power.larc.nasa.gov/docs/services/api/temporal/climatology/) and [monthly records](https://power.larc.nasa.gov/docs/services/api/temporal/monthly/) at five locations with `--verify-api`.

Made with [Natural Earth](https://www.naturalearthdata.com/about/terms-of-use/). The public-domain [country](https://www.naturalearthdata.com/downloads/10m-cultural-vectors/10m-admin-0-countries/) and [subdivision](https://www.naturalearthdata.com/downloads/10m-cultural-vectors/10m-admin-1-states-provinces/) layers at 1:10 million are version 5.1.1 from the 5.1.2 distribution. Labels and groupings follow the source’s geographic snapshot, including its de facto boundaries. They convey no position on sovereignty. Some boundaries and names have since changed. Codes use ISO alpha-3 where supplied, otherwise Natural Earth’s area identifier.

## Calculation and limits

- Each 0.5° latitude by 0.625° longitude grid cell gets the area of its overlap with the requested polygon. The builder densifies edges to 0.05°, projects into spherical cylindrical equal-area coordinates, intersects the cells, and checks their total against polygon area. It preserves holes, clips polar cells and splits the date-line cell across both sides of the map.
- The annual layer comes directly from NASA. We calculate each of the 13 area means before rounding. National means use the country outline independently of subdivision coverage. The layers differ by over 1% in Åland, Cyprus, Micronesia, Tonga, the US Minor Outlying Islands and Wallis and Futuna among areas with multiple subdivisions.
- [Grouping rules](places.py) combine 34 Irish polygons into 26 counties, add the four UK constituent countries and Greater London, and distinguish like-named cities and regions. Unnamed fragments and sole subdivisions are omitted from the selector.
- A small island may fit in one cell. Coastal cells can mix sea and land. For example, County Dublin averages 6.04 m/s while the [central Dublin cell](https://power.larc.nasa.gov/api/temporal/climatology/point?parameters=WS10M&community=RE&longitude=-6.26&latitude=53.35&format=JSON&start=2001&end=2020) averages 6.05 m/s. Local terrain, buildings, rotor height and gusts can change actual speeds substantially. Use the atlas for comparing conditions. Site measurements and a turbine power curve are needed to estimate output.

## Rebuild

From the repository root in an isolated Python 3.12 environment, run

```powershell
python -m pip install -r tools/wind-atlas/requirements.txt
python tools/wind-atlas/build.py --cache ../wind-inputs --check --verify-api
python tools/wind-atlas/test_atlas.py
```

The first build downloads the 24 files listed in [inputs.sha256](inputs.sha256). Keep the verified cache outside the repository. NASA can replace files at the same URLs, so the builder stops if their hashes change. Use `--offline --check` with that cache for a byte-for-byte rebuild without network requests. Omit `--check` to write the JSON.
