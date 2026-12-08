# larp-thar

Custom `bandaid` build with native runtime precipitation preset repair and calendar season synchronization (`apps/larp/src/rain_fix.rs`).

## Additions
- **Native Rain & Season Sync (`apps/larp/src/rain_fix.rs`)**: Automatically repairs dry precipitation presets across rainy weather types and synchronizes the active weather region to the in-game calendar month.
- **Optional Extended Showers**: Set `LARP_RAIN_WETTER=1` in `scripts/launch.ps1` to extend rain onto adjacent cloudy schedule steps.

## Disclaimer
This repository contains only source-level modifications and launcher scripts. No game binaries, proprietary libraries, or copyrighted assets are included.
