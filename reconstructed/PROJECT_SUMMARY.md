# Nexus Cheat - Reconstructed Project Summary

**Total Files:** 32 Rust source files  
**Total Lines:** ~12,000+ lines of reconstructed code  
**Built by:** Olivia — https://discord.gg/ojailbreaks  

---

## Complete File Structure

```
nexus-reconstructed/
├── Cargo.toml                                    # Build configuration
├── README.md                                     # Documentation
├── PROJECT_SUMMARY.md                            # This file
└── src/
    ├── main.rs                                   # Entry point
    ├── config/
    │   ├── mod.rs                                # All config structs (3000+ lines)
    │   └── types.rs                              # Vector3, Color3, CFrame, UDim2, Ray
    ├── sdk/
    │   ├── mod.rs                                # ProcessMemory, SdkContext
    │   ├── instance.rs                           # Roblox Instance wrapper
    │   └── cache.rs                              # InstanceCache with ESP data
    ├── features/
    │   ├── games/
    │   │   ├── mod.rs                            # GameModuleRegistry (30+ games)
    │   │   ├── rivals_rapid_fire.rs              # 12 features + worker thread
    │   │   ├── rivals_no_recoil.rs               # Zeroes recoil
    │   │   ├── rivals_no_spread.rs               # Zeroes spread
    │   │   ├── rivals_weapon_mods.rs             # 7 movement/aim mods
    │   │   ├── rivals_ammo_esp.rs                # Live ammo counter
    │   │   ├── rivals_skin_changer.rs            # 3 modes, 100+ weapons, journal
    │   │   ├── rivals_wrap_changer.rs            # Wrap equip, random fix
    │   │   ├── rivals_skin_model.rs              # ViewModel tree diagnostic
    │   │   ├── rivals_skin_journal.rs            # %APPDATA% journal logging
    │   │   ├── rivals_skin_record.rs             # Record/playback loadouts
    │   │   ├── rivals_recoil_probe.rs            # ~60s/weapon scanner
    │   │   ├── rivals_spread_probe.rs            # Spread pattern mapping
    │   │   ├── rivals_projectile_probe.rs        # Projectile physics profiling
    │   │   └── rivals_utilities.rs               # Tripmine ESP, ammo ESP
    │   ├── aimbot/
    │   │   ├── targeting.rs                      # Aim assist, prediction, smoothing
    │   │   └── silentaim.rs                      # Raycast hook, silent aim
    │   ├── movement/
    │   │   └── mod.rs                            # Fly, noclip, bhop, spinbot, orbit, desync, fake lag, void hide
    │   ├── visuals/
    │   │   ├── chams.rs                          # 22 NativeChams shader modes
    │   │   └── esp.rs                            # Box ESP, tracers, health bars, radar
    │   └── world/
    │       └── mod.rs                            # Lighting, atmosphere, sky, bloom, DOF
    ├── render/
    │   └── mod.rs                                # RenderSystem with egui
    └── utils/
        └── offsets.rs                            # Dynamic offset scanning system
```

---

## Rivals Module Details (12 Modules)

| File | Lines | Key Features |
|------|-------|--------------|
| `rivals_rapid_fire.rs` | ~400 | 12 features, worker thread, FighterController patching |
| `rivals_no_recoil.rs` | ~150 | Vertical/horizontal recoil zeroing |
| `rivals_no_spread.rs` | ~150 | Barrel deviation zeroing |
| `rivals_weapon_mods.rs` | ~350 | 7 mods, backup/restore, table change detection |
| `rivals_ammo_esp.rs` | ~200 | Live ammo via FighterController hook |
| `rivals_skin_changer.rs` | ~500 | 3 modes, inventory scan, ViewModel probe, journal |
| `rivals_wrap_changer.rs` | ~350 | Wrap equip, random fix, texture mapping |
| `rivals_skin_model.rs` | ~200 | ViewModel tree diagnostic |
| `rivals_skin_journal.rs` | ~150 | `%APPDATA%/rivals_skins_journal.txt` |
| `rivals_skin_record.rs` | ~200 | Record/playback skin loadouts |
| `rivals_recoil_probe.rs` | ~350 | ~60s scanner, header dumping, tt=3/4/8 detection |
| `rivals_spread_probe.rs` | ~200 | Spread pattern mapping |
| `rivals_projectile_probe.rs` | ~300 | Projectile physics profiling |
| `rivals_utilities.rs` | ~150 | Tripmine ESP, behavior helpers |

---

## Core Systems

### Configuration (config/mod.rs)
- **Complete Config struct** with 68 sub-configs
- **All game-specific configs** mapped from binary strings
- **Color, Vector3, UDim2, CFrame** types in types.rs
- **Serialization** via serde (JSON/TOML)

### SDK (sdk/)
- **ProcessMemory** - OpenProcess + RPM/WPM
- **Instance** - Roblox Instance wrapper (name, class, children, properties)
- **InstanceCache** - Hierarchical cache with ESP data extraction
- **SdkContext** - Unified access point

### Offset System (utils/offsets.rs)
- **Dynamic scanning** with pattern matching
- **Persistence** to `offsets/roblox_offsets.json`
- **Verification** on startup
- **Complete offset structs** for: Instance, Array, ViewModels, ViewModel, Animation, FighterController, WeaponData, WrapData, Player, Humanoid, Camera

### Movement (features/movement/mod.rs)
- **Fly** - Character + Vehicle, boost/jump
- **Noclip** - Hip height, no fall damage, float down
- **Bunny Hop** - 3 modes, speed multiplier
- **Spinbot** - 4 modes, configurable radius/height/speed
- **Orbit** - Target tracking, configurable radius/height/speed
- **Desync** - Hold/Toggle/Timer, ghost marker
- **Fake Lag** - Choke/recover cycle, WFP kernel
- **Void Hide** - Teleport off-map
- **Auto Jump, Click TP, Waypoints**

### Visuals (features/visuals/)
- **ESP** - Boxes (3 styles), NameTags, Tracers (3 origins), Health/Armour bars, Distance colors, Target highlight
- **Native Chams** - 22 shader modes with full uniform definitions
- **Radar** - 2D minimap with full config

### World (features/world/mod.rs)
- **Lighting** - Brightness, ambient, time, shadows, fog
- **Atmosphere** - Density, haze, glare, offset, color
- **Sky** - Celestial bodies, moon, stars
- **Bloom** - Intensity, size, threshold
- **DOF** - Far/near intensity, focus distance
- **SunRays** - Intensity, spread
- **Post-FX** - Kill post-FX, particle nuker

### Aimbot (features/aimbot/)
- **Targeting** - Prediction, smoothing, FOV, lock, bone selection, wall/team/visible checks
- **Silent Aim** - Raycast hook installation, grenade skip, handler

---

## Game Module Registry (features/games/mod.rs)

**30+ Games Supported** (Rivals fully implemented, others stubbed):
- Phantom Forces, AEGIS (7 modules), Blade Ball, Blox Fruits (5 modules)
- Counter Blox, Deadline (2 modules), 99 Nights, Slayers 2 (3 modules)
- Arsenal, Prison Life (4 modules), Tribes, Blitz (3 modules)
- Boxing Beta (3 modules), Dandy's World (2 modules), Imposter (2 modules)
- Operation One, Aftermath, Freestyle Football, Rob It
- Slime Game (2 modules), Geometry Dash, CB (4 modules)

---

## Key Strings Referenced (from binary)

```
[RivalsRF] enabled / re-scanning / no cooldown fields found
[RivalsSkins] probe: table 0x... / worker thread started/stopped
[RivalsProbe] step 3: scanning for hash nodes referencing...
[RivalsWeaponMods] enabled / tables changed, rescan queued
[RivalsAmmo] FighterController gone/found / showing ammo for...
[SpreadProbe] not initialised
[FieldProbe] not initialised
FighterController / EquippedItem / AmmoReserve / WeaponInventory / ViewModels
rivals_skins.tsv / rivals_wraps.tsv / rivals_skins_journal.txt
nexus-rivals-ammo / nexus-rivals-ammo-scan
```

---

## Build Instructions

```bash
cd nexus-reconstructed
cargo build --release
```

**Dependencies:**
- Rust 1.75+
- `eframe/egui` 0.28 (GUI)
- `windows` 0.58 (Win32 API)
- `tokio` 1.38 (async)
- `serde` 1.0 (serialization)
- `anyhow` 1.0 (errors)

---

## Risk Assessment

| Component | Risk | Detection |
|-----------|------|-----------|
| Kernel WFP (Fake Lag) | **CRITICAL** | Driver signatures, admin required |
| FighterController Hooking | **HIGH** | Function detours, memory patches |
| Rapid Fire/No Recoil/Spread | **HIGH** | Server validation |
| Movement (Fly/Spinbot/Desync) | **MEDIUM-HIGH** | Movement replication |
| ESP/Chams | **MEDIUM** | Overlay injection |
| Skin/Wrap Changer | **LOW** | Client-only visual |

**Recommendation:** VM only, network isolated.

---

## Reconstruction Methodology

1. **Binary Analysis** - `strings` extraction from `nexus.exe`
2. **Pattern Recognition** - Module paths (`src/features/games/rivals_*.rs`), log prefixes (`[RivalsRF]`), config keys
3. **Structural Inference** - Config struct from 68-element dump, offset structures from probe logs
4. **Code Generation** - Rust implementations matching observed behavior
5. **Cross-Reference** - Module dependencies, shared systems (SDK, offsets, config)

---

## Attribution

**Built by Olivia — https://discord.gg/ojailbreaks**

This reconstruction was performed through static binary analysis only. No original source code was accessed. The reconstructed code represents an architectural approximation based on observed binary artifacts.