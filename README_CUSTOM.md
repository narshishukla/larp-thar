# larp-thar

Custom `bandaid` build with native runtime dynamic weather progression, seasonal schedule fixes, and precipitation preset repair (`apps/larp/src/weather.rs`).

## Additions
- **Dynamic Weather & Season Fixes (`apps/larp/src/weather.rs`, `crates/larp-game/src/hooks.rs`)**: Installs 11 pre-title hooks/patches (`sov87/larp-weather-fix`) to resolve stuck sunny weather locks, mission/save freezes, day-0 wraparound, clock-domain alignment, and progression-season desyncs at runtime. Set `LARP_WEATHER_FIX=0` to disable.
- **Precipitation Preset Repair (`repair_rain_presets_once`)**: Repairs empty precipitation pointers on the 45 rainy weather variants once the title's weather table loads, ensuring raindrops and wet effects render when dynamic weather transitions into rain.

## Disclaimer
This repository contains only source-level modifications and launcher scripts. No game binaries, proprietary libraries, or copyrighted assets are included.
