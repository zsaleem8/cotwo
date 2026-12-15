# Earth terrain

The screensaver embeds `earth.bin` at compile time. It reads the map without
network or filesystem access. The 720 × 360 equirectangular grid uses
half-degree cells, west to east, starting at the north pole.
The first cell is centered at 179.75° W, 89.75° N.

The file consists of little-endian 16-bit words. Its first 361 words are
row offsets into the remaining runs, including a final end offset. Each
run packs the inclusive last column above a three-bit surface ID. The
renderer searches a single row in place without expanding the map.

| Value | Surface |
| --- | --- |
| 0 | Water |
| 1 | Open land |
| 2 | Desert |
| 3 | Forest |
| 4 | Ice |

The coastlines come from [Natural Earth’s 1:110 million land polygons](https://www.naturalearthdata.com/downloads/110m-physical-vectors/110m-land/).
The [original GeoJSON](https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_110m_land.geojson)
is included as `tools/ne_110m_land.geojson` under [Natural Earth’s public domain terms](https://www.naturalearthdata.com/about/terms-of-use/).

The generator clips hand-drawn biome outlines to the coastlines. Forests,
deserts and polar ice approximate major regions. The turquoise shelf reflects
proximity to land. These are visual cues, with no seasonal or depth data.

## Regeneration

From the repository root, use Python 3 with its standard library.

```sh
python3 tools/terrain.py
git diff --exit-code -- assets/earth.bin
cargo test terrain
```

The diff should be empty when the inputs are unchanged. Python is only
needed to regenerate the map.
