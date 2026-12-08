use std::time::Duration;

const PREFERRED_BASE: usize = 0x14000_0000;
const ADDR_TYPE_COUNT: usize = 0x14AB4_5E80;
const ADDR_TYPE_TABLE: usize = 0x14AB4_5EB8;
const ADDR_PLANS_PTR: usize = 0x14AB4_6528;
const ADDR_PLANS_COUNT: usize = 0x14AB4_6530;
const ADDR_REGIONS_PTR: usize = 0x14AB4_6538;
const ADDR_STATE: usize = 0x14AB4_6548;
const ADDR_CLOCK: usize = 0x14AB5_CDC0;

const SEASON_HASHES: [u32; 4] = [0x3eac282a, 0x6a4fdbc9, 0x91f6d955, 0x6c51f409];

pub fn spawn(image_base: usize) {
    let delta = image_base as isize - PREFERRED_BASE as isize;
    std::thread::Builder::new()
        .name("rain-fix".into())
        .spawn(move || worker(delta))
        .ok();
}

#[inline]
unsafe fn read_val<T: Copy>(addr: usize) -> T {
    unsafe { (addr as *const T).read_volatile() }
}

#[inline]
unsafe fn write_val<T>(addr: usize, val: T) {
    unsafe { (addr as *mut T).write_volatile(val) }
}

fn rainy_base_type(kind_hash: u32) -> Option<usize> {
    match kind_hash {
        0x54a69840 => Some(8),  // rain -> 0.6
        0x7d710bf6 => Some(10), // heavyrain -> 1.0
        0xe72679d5 => Some(12), // shower -> 0.2
        0x995c7f44 => Some(7),  // drizzle -> 0.4
        0x7c1c4a13 => Some(10), // thunderstorm -> 1.0
        0x6515d1fa => Some(11), // tropicalstorm -> 0.8
        _ => None,
    }
}

fn worker(delta: isize) {
    let addr = |rva: usize| (rva as isize + delta) as usize;
    let mut last_plans_ptr: usize = 0;

    loop {
        std::thread::sleep(Duration::from_secs(2));
        unsafe {
            let count = read_val::<i32>(addr(ADDR_TYPE_COUNT));
            if count <= 17 {
                continue;
            }
            let table = read_val::<usize>(addr(ADDR_TYPE_TABLE));
            if table == 0 {
                continue;
            }

            // 1. Repair broken precipitation presets for all 45 rainy weather types
            let mut fixed = 0u32;
            for i in 17..(count as usize) {
                let entry = table + i * 0x38;
                let rec = read_val::<usize>(entry + 0x30);
                if rec == 0 {
                    continue;
                }
                let kind_hash = read_val::<u32>(rec);
                let Some(base_idx) = rainy_base_type(kind_hash) else {
                    continue;
                };
                let preset_slot = entry + 0x28;
                let cur_preset = read_val::<usize>(preset_slot);
                if cur_preset != 0 && read_val::<f32>(cur_preset + 0x18) > 0.0 {
                    continue;
                }
                let want_preset = read_val::<usize>(table + base_idx * 0x38 + 0x28);
                if want_preset != 0 && read_val::<f32>(want_preset + 0x18) > 0.0 {
                    write_val::<usize>(preset_slot, want_preset);
                    fixed += 1;
                }
            }
            if fixed > 0 {
                println!("rain-fix       repaired {fixed} rainy weather presets");
            }

            // 2. Sync season to in-game calendar month (Regular mode)
            let month = read_val::<i32>(addr(ADDR_CLOCK + 8));
            if (0..=11).contains(&month) {
                let want_season = (((month + 1) % 12) / 3) as usize;
                let cur_season = read_val::<i32>(addr(ADDR_STATE));
                if cur_season >= 0 && (cur_season as usize) != want_season {
                    let regs = read_val::<usize>(addr(ADDR_REGIONS_PTR));
                    if regs != 0 && read_val::<u32>(regs + want_season * 24) == SEASON_HASHES[want_season] {
                        let subs = read_val::<u16>(regs + want_season * 24 + 0x10) as i32;
                        if read_val::<i32>(addr(ADDR_STATE + 4)) >= subs {
                            write_val::<i32>(addr(ADDR_STATE + 4), 0);
                        }
                        write_val::<i32>(addr(ADDR_STATE), want_season as i32);
                        println!("rain-fix       season updated to index {want_season}");
                    }
                }
            }

            // 3. Optional longer rain (-Wetter): set LARP_RAIN_WETTER=1 in launch.ps1 to enable
            if std::env::var("LARP_RAIN_WETTER").is_ok_and(|v| v.trim() == "1") {
                let plans = read_val::<usize>(addr(ADDR_PLANS_PTR));
                if plans != 0 && plans != last_plans_ptr {
                    last_plans_ptr = plans;
                    let plan_n = (read_val::<u16>(addr(ADDR_PLANS_COUNT)) as usize).min(1024);
                    let mut seen = Vec::new();
                    for i in 0..plan_n {
                        let ty_arr = read_val::<usize>(plans + i * 80 + 0x20);
                        let n = (read_val::<u16>(plans + i * 80 + 0x38) as usize).min(64);
                        if ty_arr == 0 || seen.contains(&ty_arr) {
                            continue;
                        }
                        seen.push(ty_arr);
                        let orig_types: Vec<u32> = (0..n).map(|j| read_val::<u32>(ty_arr + j * 4)).collect();
                        let kinds: Vec<u32> = orig_types
                            .iter()
                            .map(|&t| {
                                let r = read_val::<usize>(table + (t as usize) * 0x38 + 0x30);
                                if r != 0 { read_val::<u32>(r) } else { 0 }
                            })
                            .collect();
                        for j in 0..n {
                            if rainy_base_type(kinds[j]).is_none() {
                                continue;
                            }
                            for k in [j.wrapping_sub(1), j + 1] {
                                if k < n && matches!(kinds[k], 0xbb898d2d | 0x30fdaf5c | 0xd978b73f | 0xe7722212) {
                                    write_val::<u32>(ty_arr + k * 4, orig_types[j]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
