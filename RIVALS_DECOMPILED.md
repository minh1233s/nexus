# Rivals Module — Full Decompiled Reconstruction

**Target Game:** Rivals (Roblox)  
**Nexus Modules:** 12 dedicated modules + shared combat/movement/visuals  
**Architecture:** FighterController hooking, ViewModel tree scanning, offset probing, live memory patches

---

## Module Map (from source paths)

```
src/features/games/
├── rivals_ammo_esp.rs        # Live ammo counter (FighterController hook)
├── rivals_rapid_fire.rs      # Fire rate, cooldown, reload, ADS, ammo, flash, suppression, stamina, speed, jump, grenade, tracer
├── rivals_no_recoil.rs       # Vertical/horizontal recoil zeroing
├── rivals_no_spread.rs       # Barrel deviation zeroing
├── rivals_weapon_mods.rs     # Movement/aim zoom/swap/walk speed mods
├── rivals_skin_changer.rs    # Full skin system (model/icon/FX/icon-only, wrap changer, inventory, journal)
├── rivals_wrap_changer.rs    # Wrap equip any owned, random fix, texture mapping
├── rivals_skin_model.rs      # ViewModel tree diagnostic, skin definition parsing
├── rivals_skin_journal.rs    # %APPDATA%/rivals_skins_journal.txt logging
├── rivals_skin_record.rs     # Skin recording/playback
├── rivals_recoil_probe.rs    # Per-weapon recoil pattern scanning (~1 min/weapon)
├── rivals_spread_probe.rs    # Spread pattern mapping
├── rivals_projectile_probe.rs # Projectile physics profiling
└── rivals_utilities.rs       # Tripmine ESP, ammo ESP, behavior helpers
```

---

## rivals_rapid_fire.rs — Complete Feature Set

**Config Struct:** `RivalsRapidFireConfig`

| Feature | Implementation | Config Key |
|---------|----------------|------------|
| **Fire Rate Scale** | Multiplies weapon fire rate | `rapid_fire_scale` |
| **No Cooldown** | Removes fire cooldown | `rapid_fire_scale` (0.02s floor) |
| **Auto Reload** | Presses R at 0 ammo | `auto_release_sec` / `autoclicker_toggle` |
| **Fast ADS** | Instant aim-down-sights | `ads` (Fast ADS) |
| **Infinite Ammo** | Uses game's Infinite Ammo curse | `infinite_ammo` |
| **No Flash** | Flashbang immunity | `no_flash` |
| **No Suppression** | Suppression immunity | `plr_suppression` |
| **Stronger Grenade Throw** | Increased throw distance | `plr_grenade_throw_strength` |
| **Infinite Stamina** | Sprint/jump never drain | `plr_stamina_run_drain` |
| **Speed Boost** | Walk/sprint multiplier | `plr_speed` |
| **Jump Boost** | Jump height multiplier | `plr_jump_multiplier` |
| **Tracer Size** | Bullet tracer visual scale | `tracer_size` |
| **Shotgun Pellets** | More pellets per shot | `plr_shotgun_pellets` (implied) |
| **Exact Ammo Count** | Precise mag check (hold R) | `plr_arm_stamina_drain` (Steady Aim) |

**Log Events:**
```
[RivalsRF] enabled
[RivalsRF] re-scanning (attempt N)
[RivalsRF] no cooldown fields found (attempt N)
[RivalsRF] previous session's worker exiting without restoring
failed to spawn rivals-rf-patch thread
Finding tables → Validating
```

**Worker Thread:** Scans for FighterController, patches cooldown/fire rate fields live. Re-scans on table changes.

---

## rivals_no_recoil.rs / rivals_no_spread.rs

| Module | Action | Target |
|--------|--------|--------|
| **rivals_no_recoil** | Holds vertical + sideways recoil at 0 | `plr_recoil` (Recoil multiplier 0 = view stays still) |
| **rivals_no_spread** | Holds barrel deviation at 0 | `no_barrel_deviation` / `plr_barrel_deviation` (shots leave straight) |

**Config:** `RivalsNoRecoilConfig` / `RivalsNoSpreadConfig` (empty structs — toggle only)

---

## rivals_weapon_mods.rs

**Config Struct:** `RivalsWeaponModsConfig` (implied)

| Feature | Description | String Reference |
|---------|-------------|------------------|
| **Faster Aim** | Reduced aim transition time | `Faster Aim` |
| **Fast Dash** | Reduced dash cooldown | `Fast Dash` |
| **Long Dash** | Increased dash distance | `Long Dash` |
| **Full Aim Zoom** | Maximum ADS zoom | `Full Aim Zoom` |
| **Minimal Aim Zoom** | Minimum ADS zoom | `Minimal Aim Zoom` |
| **Fast Weapon Swap** | Instant weapon switching | `Fast Weapon Swap` |
| **Faster Walk** | Increased walk speed | `Faster Walk` |

**Log Events:**
```
[RivalsWeaponMods] enabled
tables changed, rescan queued
originals restored
switched to its FighterController
```

**Worker:** Hooks FighterController weapon handling, patches animation speeds, zoom levels, swap timing.

---

## rivals_ammo_esp.rs

**Config Key:** `ammo_esp` (in `RivalsUtilitiesConfig`)

| Feature | Implementation |
|---------|----------------|
| **Live Ammo Counter** | Reads `FighterController` → `EquippedItem` → `AmmoReserve` |
| **Per-Weapon Tracking** | Updates on weapon swap |
| **Auto-Refresh** | Rescans on new server / FighterController change |

**Log Events:**
```
nexus-rivals-ammo-scan
nexus-rivals-ammo
[RivalsAmmo] FighterController gone
[RivalsAmmo] found FighterController
[RivalsAmmo] showing ammo for <weapon>
[RivalsAmmo] same FighterController after refresh
using the last-fired weapon [RivalsAmmo] EquippedItem holds
```

**Code Path:** `src/features/games/rivals_ammo_esp.rs:554,768`

---

## rivals_skin_changer.rs — Full Skin System

**Config Struct:** `RivalsSkinsConfig` (implied)

### Modes
| Mode | Description | String Reference |
|------|-------------|------------------|
| **FULL** | Model, icon, and animations change | `FULL model, icon and animations change` |
| **ICON ONLY** | Only menus change (model can't go in yet) | `ICON ONLY its model can't go in yet; only menus change` |
| **FX** | Adds sounds or tracers | `FX adds sounds or tracers` |

### Weapon Categories
```
Pistols: KEY-47, Balloon Bow, Bat Bow, Beloved Bow, Key Bow, Palm Bow, Mega Drill, Arch Crossbow, Crossbow, Cursed Daggers, Firework Gun, Banana Flare, Cruise Revolver, Keyvolver, Cupcake Launcher, Firework Launcher, Nuke Launcher, Pumpkin Launcher, Rocket Launcher, RPKEY, Spaceship Launcher, Squid Launcher, Sundae Launcher, Advanced Satchel, Bag o' Money, Notebook Satchel, Pizza Box, Suspicious Gift, Keyshot, Warpeye, Warpstar, Warpstone, Cerulean Axe, Aqua Burst, Electro Rifle, Sand Bullpup Burst, Spectral Burst, Bubble Distortion, Cyber Distortion, Experiment D15, Magma Distortion, Plasma Distortion, Sleighstortion, Enerkey Pistols, Apex Rifle, Enerkey Rifle, Hacker Rifle, New Year Energy Rifle, Sol Rifle, Soul Rifle, Void Rifle, Exogourd, Midnight Festive Exogun, Pearl Exogun, Ray Gun, Repulsor, Singularity, Wondergun, Boxing Gloves, Bubblethrower, Extinguisher, Glitterthrower, Glorious Flamethrower, Jack O'Thrower, Keythrower, Lamethrower, Pixel Flamethrower, Rainbowthrower, Snowblower, Disco Ball, Lightbulb, Bubble Ray, Gum Ray, Spider Ray, Temporal Ray, Wrapped Freeze Ray, Fishing Rod, Genie Lamp, Lasso, Web Shooters, Batnade, Cuddle Bomb, Fizz Bomb, Frozen Grenade, Jingle Grenade, Balloon Launcher, Coconut Launcher, Gearnade Launcher, Skull Launcher, Snowball Launcher, Swashbuckler, Uranium Launcher, Soul Grenade, Whoopee Cushion, Batblade, Boneblade, Gunsaw, Keyblade, Gumball Handgun, Hand Gun, Sandgun, Arch Katana, Keytana, Lightning Bolt, New Year Katana, Pixel Katana, Riptide Katana, Saber, Ban Hammer, Clown Hammer, Starforge Maul, Medkit, Fighter Jet, Lasergun 3000, Pixel Minigun, Arch Molotov, Lava Lamp, Paintballoon Gun, Snowball Gun, Permasand, Starforge Permafrost, Temporal Permafrost, Xenofrost, Energy Shield, Masterpiece, Tombstone Shield, Bubble Shorty, Demon Shorty, Shotkey, Event Horizon, Keyper, Key Spray, Spray Bottle, Dev-in-the-Box, Don't Press, Hazard Sign, Pot o' Keys, Spring, Trick or Treat, Demon Uzi, Electro Uzi, Keyzi, Money Gun, Water Uzi, Mimic Wildcat, Plasma Wildcat, Shadow Wildcat
```

### Features
| Feature | Implementation |
|---------|----------------|
| **Inventory Scan** | Scans `WeaponInventory` strings, interned strings, hash nodes |
| **Tree Probe** | `ViewModels` @ offset, `DataModel` resolution, `Weapons` folder enumeration |
| **Skin Application** | `apply skin`, `restore skin`, `restore all`, `rescan`, `probe` |
| **Journal Logging** | `%APPDATA%/rivals_skins_journal.txt` — name, icon asset ID, rarity, full |
| **Icon List Cache** | `rivals_skins.tsv` — name<TAB>icon asset id<TAB>rarity<TAB>full |
| **Worker Thread** | Spawns on Rivals server join, stops on leave |

**Log Events:**
```
[RivalsSkins] probe: table 0x...
[RivalsSkins] probe: == done
[RivalsSkins] tree probe: ViewModels @0x...
[RivalsSkins] tree probe: DataModel=0x...
[RivalsSkins] tree probe: sample skin '...'
[RivalsSkins] probe: layout: string tag ...
[RivalsSkins] table layout: array part = count +0x...
[RivalsSkins] table layout: node-array pointer is header +0x...
[RivalsSkins] inventory search: strings WeaponInventory x...
[RivalsSkins] inventory search: type tags: string ...
[RivalsSkins] couldn't save the icon list: ...
[RivalsSkins] icon list loaded from disk: ...
[RivalsSkins] worker thread started/stopped
[RivalsSkins] failed to spawn worker thread
Q ignored: the skin changer worker isn't running (switch it on in a Rivals server)
equip a fixed wrap you own in Rivals
No wrap equipped
equip any wrap you own on it in Rivals
Waiting for the game (join a Rivals server)
Reading the wrap list (10s)
respawn to see it
the picked weapons need a fixed wrap equipped in Rivals first (not none, not Random)
make sure "Wraps Disabled" is off in Rivals settings
```

**Offset Probing:**
- Header dumps for field offset discovery
- Hash node matching for string fields
- Len@data-4 for string length detection
- tt=3 (f64), tt=4 (inline vector), tt=8/2 (pointer to floats)

---

## rivals_wrap_changer.rs

**Config Key:** `rivals_wraps` (in Config)

| Feature | Implementation |
|---------|----------------|
| **Equip Any Owned Wrap** | Overrides equipped wrap on weapon |
| **Random Wrap Fix** | Forces specific wrap when "Random" selected in Rivals settings |
| **Texture Folder Mapping** | `rivals_wraps.tsv` — name<TAB>rarity<TAB>kind t/m/c<TAB>image id<TAB>colour rrggbb<TAB>animated<TAB>material<TAB>texture folder<TAB>description |
| **Color3 Parsing** | Float3 at userdata +0x... |
| **Inventory Restore** | `your own wraps are back` on disable |

**Log Events:**
```
[RivalsWraps] wrap list not in memory yet
[RivalsWraps] wrap list loaded from disk: ...
[RivalsWraps] Color3 floats at userdata +0x...
[RivalsWraps] couldn't save the wrap list: ...
[RivalsWraps] Texture content pointer moved to +0x...
[RivalsWraps] inventory list not found
equip any wrap you own on it in Rivals
its wrap is set to Random in Rivals
needs "Wraps Disabled" off in Rivals settings
A pick stands in for the wrap equipped on that weapon, so it needs a fixed wrap equipped in Rivals. Weapons wearing the same equipped wrap show the same pick
```

**Dependency:** Requires fixed wrap equipped in Rivals (not None, not Random).

---

## rivals_skin_model.rs

**Purpose:** ViewModel tree diagnostic & skin definition parsing

| Feature | Implementation |
|---------|----------------|
| **ViewModels Tree** | Dumps `PlayerScripts.Assets.Key.nade.Medkit.Flare Gun.ItemVisualShell` hierarchy |
| **Skin Definition Parsing** | Reads skin metadata from game assets |
| **Diagnostic Output** | Logs tree structure for offset discovery |

**Log Event:**
```
PlayerScriptsAssetsKeynadeMedkitFlare GunItemVisualShell
event src/features/games/rivals_skin_model.rs:472
```

---

## rivals_skin_journal.rs

**Output:** `%APPDATA%/rivals_skins_journal.txt`

| Field | Format |
|-------|--------|
| **name** | Skin display name |
| **icon asset id** | Roblox asset ID |
| **rarity** | Common/Uncommon/Rare/Epic/Legendary/etc. |
| **full** | Boolean (full model change) |

**Log Event:**
```
FirstPersonAPPDATArivals_skins_journal.txt
event src/features/games/rivals_skin_journal.rs:198
```

---

## rivals_skin_record.rs

**Purpose:** Skin recording/playback system

| Feature | Implementation |
|---------|----------------|
| **Record** | Captures applied skin state per weapon |
| **Playback** | Restores recorded skin loadout |
| **Persistence** | Survives session/restart |

**Log Events:** (20+ event lines in binary)
```
event src/features/games/rivals_skin_record.rs:478,689,80,1287,1369,1420,1640,1644,1652,1656,1661,1720,1748,1762,1772,1781,1782,1791,1793,1801,1813,1822,1827,1835,1924,1949,2068,2077,2104,2111,2117
```

---

## rivals_recoil_probe.rs

**Purpose:** Per-weapon recoil pattern scanner (~1 minute per weapon)

**Process:**
1. Equip weapon in match
2. Probe takes ~60 seconds
3. Logs: throw charge times, aim speed, bow release, melee reach, speed boosts, live ammo

**Log Events:**
```
[RivalsProbe] step 3: scanning for hash nodes referencing ...
[RivalsProbe] no hash nodes matched in ...
[RivalsProbe] no field-name strings found
[RivalsProbe] could not read the 32 bytes before the string
[RivalsProbe] len@data-4 = ...
[RivalsProbe] as Udata: len=...
[RivalsProbe] as f64=...
[RivalsProbe] payload @+0x...
[RivalsProbe] Nothing was written. tt=3 means a plain f64 the existing[RivalsProbe] patcher could already handle; tt=4 is an inline vector;[RivalsProbe] tt=8 or 2 means the floats live behind the pointer above.
[RivalsProbe] See the header dumps above: the offset whose len matches the field's[RivalsProbe] character count is the header size this Roblox build uses.
[RivalsProbe] 
[RivalsProbe]   
[RivalsProbe]    -32..0: 
[RivalsProbe]    base=data-0x...
[RivalsProbe] 
[RivalsProbe]   value is a pointer 0x...
```

**Config:** `rivals_recoil_probe` event at line 428

---

## rivals_spread_probe.rs

**Purpose:** Spread pattern mapping

**Log Events:**
```
[SpreadProbe] not initialised
event src/features/games/rivals_spread_probe.rs:127,136,190,194,200,212,258,265,271,277,285,291,304,315,324,331
```

---

## rivals_projectile_probe.rs

**Purpose:** Projectile physics profiling (velocity, drop, travel time)

**Log Events:**
```
[FieldProbe] not initialised
event src/features/games/rivals_projectile_probe.rs:157,166,224,228,234,267,269,314,326,345,348,350,362,374,420,433,440,443,450,452,499,513,517,539,541,548
```

---

## rivals_utilities.rs

**Config Struct:** `RivalsUtilitiesConfig`
```rust
struct RivalsUtilitiesConfig {
    tripmine_esp: bool,
    ammo_esp: bool,
}
```

| Feature | Implementation |
|---------|----------------|
| **Tripmine ESP** | Shows placed tripmines through walls |
| **Ammo ESP** | Integrated with `rivals_ammo_esp` |
| **Behavior Helpers** | Game-specific utilities |

**Log Event:**
```
Behaviorevent src/features/games/rivals_utilities.rs:173
```

---

## Shared Systems Used by Rivals

### Aim/Targeting (from `aimbot/`, `combat/`)
- **Silent Aim** — `Mouse silent aimFor Da Hood and Hood Modded. Changes where the game thinks your mouse is pointing.Not for Phantom Forces or Rivals` → Rivals uses separate `Camera Aim` / `Viewport Aim` / `Magic Bullet`
- **Magic Bullet** — `AEGIS: turns the camera frame each shot is taken from, without moving your view`
- **Wall Bang** — `Redirects raycasts without moving your aim; damage depends on the game`
- **Raycast Hook** — `WorldRoot:Raycast` interception, diagnostic logging to `nexus.log`

### Movement (from `movement/mod.rs`)
- **Fly** — `Works best in Rivals. R6 games may vary.`
- **Vehicle Fly** — `Sit in a vehicle to fly it.`
- **Spinbot** — `Works best in Rivals.`
- **Bunny Hop** — `Works best in Rivals.`
- **Orbit** — `Works best in Rivals.`
- **Void Hide** — `Teleports you off the map to avoid hits.`

### Visuals (from `visuals/`, `render/menu_full/esp.rs`)
- **Box ESP / Name Tags / Health Bars / Armour Bars** — Standard ESP
- **Chams / Mesh Chams / Native Chams** — 22 shader modes
- **Distance Colors / Target Highlight / Team Check / Hide Dead / Show Bots / Zombies Mode / Scope Line**
- **Free Camera / Mesh Cams / Mem Cams / Korblox / Headless / Hide Face**

---

## Config Integration (from Config struct dump)

```rust
// Rivals-specific configs in main Config
rivals_no_recoil: RivalsNoRecoilConfig,      // empty struct
rivals_no_spread: RivalsNoSpreadConfig,      // empty struct
rivals_hitreg: RivalsHitregConfig,           // (undefined in strings)
rivals_utilities: RivalsUtilitiesConfig {    // tripmine_esp, ammo_esp
    tripmine_esp: bool,
    ammo_esp: bool,
}
rivals_aim: RivalsAimConfig,                 // (aimbot settings)
rivals_movement: RivalsMovementConfig {      // fast_dash, long_dash, fast_walk
    fast_dash: bool,
    long_dash: bool,
    fast_walk: bool,
}
rivals_rapid_fire: RivalsRapidFireConfig,    // all RF features
rivals_skins: RivalsSkinsConfig,             // skin changer
rivals_wraps: RivalsWrapsConfig,             // wrap changer
```

---

## Offset / Memory Layout (inferred from probes)

### FighterController Structure
```
FighterController
├── EquippedItem → WeaponData
│   ├── AmmoReserve (live ammo)
│   ├── FireRate / Cooldown fields (patched by rapid_fire)
│   ├── RecoilPattern (probed by recoil_probe)
│   ├── SpreadPattern (probed by spread_probe)
│   └── ProjectileData (probed by projectile_probe)
├── ViewModels (skin changer tree root)
│   └── Weapons folder → per-weapon ViewModel
└── MovementState (dash, walk, aim zoom)
```

### ViewModel Tree (Skin Changer)
```
ViewModels @ offset (probed)
├── DataModel = 0x... (resolved)
├── Weapons folder (enumerated)
│   ├── Weapon entries (array part = count +0x...)
│   │   ├── Header (size detected via len@data-4)
│   │   ├── Hash nodes (string fields)
│   │   ├── Skin data (model, icon, animations, FX)
│   │   └── Wrap data (texture folder, color3, animated, material)
```

### Offset Discovery Method
1. **String scanning** — `WeaponInventory`, interned strings, hash nodes
2. **Header dumping** — Len@data-4 for string length → header size
3. **Pointer chasing** — tt=3 (f64), tt=4 (inline vec), tt=8/2 (pointer to floats)
4. **Pattern matching** — Field name strings → offset calculation
5. **Persistence** — Save to `offsets/` for fast reload

---

## Worker Thread Lifecycle

| Module | Thread Behavior |
|--------|-----------------|
| **rivals_rapid_fire** | Scans FighterController → patches cooldown/fire rate → re-scans on table change |
| **rivals_skin_changer** | Spawns on Rivals server join → scans ViewModels → applies skins → stops on leave |
| **rivals_wrap_changer** | Inventory list monitoring → applies wraps on equip |
| **rivals_ammo_esp** | Live FighterController hook → updates on weapon swap |
| **rivals_recoil_probe** | One-shot per weapon (~60s) → logs pattern → exits |
| **rivals_spread_probe** | One-shot per weapon → logs pattern → exits |
| **rivals_projectile_probe** | One-shot per weapon → logs physics → exits |

**Thread Events:**
```
[RivalsRF] enabled / re-scanning / no cooldown fields found / previous session's worker exiting
[RivalsSkins] worker thread started/stopped / failed to spawn / toggled
[RivalsWeaponMods] enabled / tables changed, rescan queued
[RivalsAmmo] FighterController gone/found / showing ammo for / same after refresh
```

---

## Dependency Chain

```
Rivals Server Join
    ↓
Offset Loading (offsets/ or fresh scan)
    ↓
FighterController Resolution
    ├→ rivals_rapid_fire (patches fire rate/cooldown)
    ├→ rivals_no_recoil (zeroes recoil)
    ├→ rivals_no_spread (zeroes deviation)
    ├→ rivals_weapon_mods (patches dash/zoom/swap/walk)
    ├→ rivals_ammo_esp (hooks EquippedItem.AmmoReserve)
    ├→ rivals_skin_changer (spawns worker, scans ViewModels)
    │    └→ rivals_wrap_changer (applies wraps)
    │    └→ rivals_skin_model (diagnostic)
    │    └→ rivals_skin_journal (logs)
    │    └→ rivals_skin_record (records)
    ├→ rivals_recoil_probe (on-demand, ~60s/weapon)
    ├→ rivals_spread_probe (on-demand)
    ├→ rivals_projectile_probe (on-demand)
    └→ rivals_utilities (tripmine ESP, ammo ESP)
```

---

## Risk Assessment (Rivals-Specific)

| Component | Risk | Detection Vector |
|-----------|------|------------------|
| **FighterController Hooking** | **HIGH** | Function detour, memory patch |
| **Rapid Fire Patches** | **HIGH** | Server-side fire rate validation |
| **No Recoil/Spread** | **HIGH** | Server hit validation, anti-cheat heuristics |
| **Weapon Mods (Dash/Zoom)** | **MEDIUM-HIGH** | Movement replication checks |
| **Skin Changer** | **LOW** | Client-only visual, no server impact |
| **Wrap Changer** | **LOW** | Client-only visual |
| **Ammo ESP** | **MEDIUM** | Memory read (RPM) detectable |
| **Probes (Recoil/Spread/Projectile)** | **LOW-MED** | One-shot, no persistent hooks |
| **Movement (Fly/Bhop/Spinbot)** | **HIGH** | Server movement validation |

**Mitigation:** Legit settings (low fire rate scale, humanized smoothing), avoid obvious movement exploits in ranked.

---

## File Artifacts (Rivals)

| File | Purpose |
|------|---------|
| `rivals_skins.tsv` | Skin icon cache (name, asset ID, rarity, full) |
| `rivals_wraps.tsv` | Wrap cache (name, rarity, kind, image ID, color, animated, material, texture folder, description) |
| `%APPDATA%/rivals_skins_journal.txt` | Audit log of skin changes |
| `animations_<place>.json` | Scanned animation data |
| `offsets/` | Cached FighterController/ViewModel offsets |
| `nexus.log` | Probe results, hook counters, offset scans |

---

## Key Strings for Signature Detection

```
"[RivalsRF]"
"[RivalsSkins]"
"[RivalsProbe]"
"[RivalsWeaponMods]"
"[RivalsAmmo]"
"[SpreadProbe]"
"[FieldProbe]"
"FighterController"
"EquippedItem"
"AmmoReserve"
"WeaponInventory"
"ViewModels"
"rivals_skins_journal.txt"
"rivals_skins.tsv"
"rivals_wraps.tsv"
"nexus-rivals-ammo"
"nexus-rivals-ammo-scan"
```