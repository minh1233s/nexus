# Nexus Cheat - Game Module Feature Breakdowns (Complete)

---

## Rivals (Primary Focus) — Already Documented

---

## Phantom Forces
**Module:** `phantom_forces` (referenced in game_support)

| Feature | Description |
|---------|-------------|
| **Silent Aim** | Redirects raycasts without moving camera |
| **Wall Bang** | Shoot through penetrable walls |
| **Weapon Mods** | Fire rate, recoil, spread, reload modifications |
| **Aim Assist** | Prediction, smoothing, FOV, bone targeting |
| **Triggerbot** | Auto-fire on crosshair overlap |

---

## AEGIS
**Modules:** `aegis_bones`, `aegis_gun_mods`, `aegis_held`, `aegis_probe`, `aegis_records`, `aegis_life`, `aegis_magic_bullet`

| Module | Features |
|--------|----------|
| **aegis_bones** | Bone ESP / skeleton visualization |
| **aegis_gun_mods** | `bomb_esp` (dropped bombs), `dropped_items` ESP, `bullet_lead` (projectile prediction), `skip_protected` (ignore protected players), `live_poser` (real-time pose), `rapid_fire`, `fire_rate_mult`, `no_recoil`, `full_auto` |
| **aegis_held** | Held item manipulation / inspection |
| **aegis_probe** | Weapon scanning / data collection |
| **aegis_records** | Data logging / persistence |
| **aegis_life** | Health/life tracking, player records |
| **aegis_magic_bullet** | Per-shot camera frame redirect (AEGIS mode) |

---

## Blade Ball
**Module:** `blade_ball`

| Feature | Description |
|---------|-------------|
| **Auto Parry** | Automatic parry timing on ball approach |
| **Auto Ability** | Auto-use character abilities |
| **Spam Click** | Rapid-click for manual parry backup |

---

## Blox Fruits
**Modules:** `blox_fruits_energy`, `blox_fruits_observation`, `blox_fruits_probe`, `blox_fruits_weapon_mods`, `blox_fruits_aim_assist`

| Module | Features |
|--------|----------|
| **blox_fruits_energy** | Infinite Energy — holds Energy at max for infinite Geppo (skyjumps) and dashing |
| **blox_fruits_observation** | Observation Haki — `Overwrites ObservationManager.active=true and radius. Restores shipped values on disable` |
| **blox_fruits_probe** | Weapon/ability scanning |
| **blox_fruits_weapon_mods** | Weapon stat modifications |
| **blox_fruits_aim_assist** | Aim assist with `keeps its own wrap` — game-specific prediction |

---

## Counter Blox
**Module:** `counter_blox`

| Feature | Description |
|---------|-------------|
| **Fast Equip** | Instant weapon switching |
| **Reload Scale** | Reload speed multiplier |
| **Anti-Aim Punch** | Negate aim punch on hit |
| **Bomb HUD** | C4/defuse timer display |
| **Anti-Smoke** | Smoke grenade transparency |
| **Weapon ESP** | Gun/equipment through walls |
| **No Scope Blur** | Remove sniper scope blur |
| **Hostage ESP** | Hostage location tracking |
| **Skin Changer** | `skins_ct`, `skins_t`, `skins_knife`, `pools_ct`, `pools_t`, `pools_knife`, `skin_shuffle` |

---

## Deadline
**Modules:** `deadline_mods`, `deadline_probe`

| Feature | Description |
|---------|-------------|
| **No Barrel Deviation** | Shots leave perfectly straight |
| **Steady Aim** | Arm stamina never drains (hold breath infinite) |
| **Infinite Stamina** | Sprint/jump never drain stamina |
| **Speed Boost** | Walk/sprint multiplier |
| **Jump Boost** | Jump height multiplier |
| **Grenade Throw Boost** | Further grenade throws |
| **No Suppression** | Suppression effect immunity |
| **Exact Ammo** | Precise mag count on hold-R |
| **No Flash** | Flashbang immunity |
| **Rapid Fire Scale** | Fire rate multiplier |
| **Tracer Size** | Bullet tracer visual scale |
| **Clear Smoke** | Smoke grenade opacity = 0 |

---

## 99 Nights in the Forest
**Module:** `ninety_nine_days`

| Feature | Description |
|---------|-------------|
| **Animal ESP** | Wildlife tracking |
| **Hostile NPC ESP** | Enemy AI tracking |
| **Friendly NPC ESP** | Ally AI tracking |
| **Resource ESP** | Material/node locations |
| **Crafting ESP** | Crafting station locations |
| **Chest ESP** | Loot container tracking |
| **Quest ESP** | Quest objective markers |
| **Entity Names** | Label all entities |
| **Survival HUD** | Stats overlay (hunger, thirst, etc.) |
| **Kids Tracker** | Child NPC tracking (game mechanic) |

---

## Slayers 2
**Modules:** `slayers2_stats`, `slayers2_combat`, `slayers2_probe`

| Module | Features |
|--------|----------|
| **slayers2_stats** | Combat stat tracking / display |
| **slayers2_combat** | `Auto-block`, `counters`, `rapid punch`, `Combat speed` (faster punch cooldown), `Quicker dodges` (chainable), `Auto dodge` (Q/E on animation start), `Auto block (Space)`, `Auto power punch (R) at 100% meter`, `Rapid punch (LMB)` with stamina reserve, `Stamina reserve` threshold, `Reaction delay`, `Counter punches`, `Punch interval` (250ms game limit), `Counter delay` |
| **slayers2_probe** | Animation/attack data scanning |

---

## Arsenal
**Module:** `arsenal` (referenced in Config)

| Feature | Description |
|---------|-------------|
| **Infinite Ammo** | Uses game's own Infinite Ammo curse |
| **Fast Fire Rate** | Every weapon max ROF |
| **All Auto** | Semi-auto → full-auto conversion |
| **Arsenal Skins** | Skin changer (marked "removed" in menu) |

---

## Prison Life
**Modules:** `prison_life_items`, `prison_life_guns`, `prison_life_player`, `prison_life_world`

| Module | Features |
|--------|----------|
| **prison_life_guns** | `AutoFire`, `Spread`, `Radius`, `ProjectileCount`, `Range`, `ToolType`, `MaxAmmo`, `Local_CurrentAmmo` — full gun stat override |
| **prison_life_items** | Item ESP / interaction |
| **prison_life_player** | `Doors`, `Cells` — door/cell manipulation |
| **prison_life_world** | `Killfeed` — kill log tracking |

---

## Tribes (3v3)
**Modules:** `tribes`, `tribes_probe`

| Feature | Description |
|---------|-------------|
| **Tribal Combat** | 3v3 specific features |
| **Probe Scanning** | Game data collection |

---

## Blitz (FPS)
**Modules:** `blitz_hit_reveal`, `blitz_probe`, `blitz_weapon_mods`

| Module | Features |
|--------|----------|
| **blitz_hit_reveal** | Hit marker / damage indicator |
| **blitz_probe** | Weapon/character scanning |
| **blitz_weapon_mods** | Weapon stat modifications |

---

## Boxing Beta
**Modules:** `boxing_combat`, `boxing_fight`, `boxing_probe`

| Module | Features |
|--------|----------|
| **boxing_combat** | `Stamina`, `Ultimate`, `Power punch`, `Rapid punch`, `Reactions` (auto dodge/block/counter) |
| **boxing_fight** | `Stamina`, `Ultimate Level` tracking, `first power punch fired (meter full)` event |
| **boxing_probe** | Animation/attack profiling |

---

## Dandy's World
**Modules:** `dandys_world_esp`, `dandys_world_stats`

| Module | Features |
|--------|----------|
| **dandys_world_esp** | `Monster ESP`, `Generator ESP`, `Ally ESP`, `Auto skill-check` (horizontal bar, aims for Great/Super), `Fast decode`, `Decode mult`, `Low detection`, `Stealth mult`, `Run speed`, `Run speed mult`, `FlagsOnly` |
| **dandys_world_stats** | `MaxStamina`, `OffBalance`, `CurrentStamina`, `DecodeSpeedModifier`, `StealthModifier`, `RunSpeedModifier` — stat tracking/modification |

---

## Imposter (Among Us style)
**Modules:** `imp_world`, `imp_probe`

| Module | Features |
|--------|----------|
| **imp_world** | `BODY` / `DECOY` ESP, `CrewNumber`, `ImpostersNumber`, `Neutral`, `Threat`, `Tasks`, `AllTasksCompleted`, `TasksGameStartTime`, `InteractionAction`, `Bodies`, `Humanoids`, `TricksterBodyPointer` — full game state tracking |
| **imp_probe** | Role/state scanning |

---

## Operation One
**Module:** `operation_one_mods`

| Feature | Description |
|---------|-------------|
| **Weapon Modifications** | Game-specific weapon stat overrides |

---

## Aftermath
**Module:** `aftermath`

| Feature | Description |
|---------|-------------|
| **Post-Apocalypse Features** | Scavenging, survival, combat enhancements |

---

## Freestyle Football
**Module:** `freestyle_football`

| Feature | Description |
|---------|-------------|
| **Ball Control** | `Reach`, `Stamina`, `Ball marker` |
| **Client-side** | `Everything here runs on your own client` |

---

## Rob It
**Module:** `rob_it`

| Feature | Description |
|---------|-------------|
| **Document ESP** | Mission documents |
| **Cash ESP** | Currency pickups |
| **Valuable ESP** | High-value items |
| **Key Item ESP** | Quest keys |
| **Misc ESP** | Other interactables |
| **Max Distance** | Configurable range |

---

## Slime Game
**Modules:** `slime_gate_bypass`, `slime_rapid_fire`

| Module | Features |
|--------|----------|
| **slime_gate_bypass** | Gate/door bypass (clip through) |
| **slime_rapid_fire** | Rapid fire for slime weapons |

---

## Geometry Dash
**Module:** `geometry_dash`

| Feature | Description |
|---------|-------------|
| **Auto-play** | Level completion automation |
| **Noclip** | Pass through obstacles |

---

## CB (Counter Blox / Custom)
**Modules:** `cb_extras`, `cb_skins`, `cb_weapon_mods`, `cb_world`

| Module | Features |
|--------|----------|
| **cb_extras** | `Timer`, `Defused`, `Exploded`, `RoundOver`, `BlindDuration`, `Deafen`, `BlndAng`, `Scope`, `Crosshairs`, `Blur` — round/tactical info |
| **cb_skins** | Skin system (CT/T sides, knives, pools) |
| **cb_weapon_mods** | Weapon stat modifications |
| **cb_world** | `Hostage` ESP, world state tracking |

---

## Universal Combat Features (Cross-Game)
**Modules:** `combat/hitbox.rs`, `combat/rapid_swing.rs`, `combat/raycast_host.rs`, `combat/raycast_silent.rs`, `combat/wall_bang.rs`, `combat/magic_bullet.rs`

| Feature | Implementation |
|---------|----------------|
| **Hitbox Expander** | `hitting a player part over 2.2 studs is reported to the server` — expands hit detection radius |
| **Rapid Swing** | Melee attack speed increase |
| **Raycast Host** | Central raycast interception hub |
| **Raycast Silent** | Silent aim raycast redirection |
| **Wall Bang** | `Redirects raycasts without moving your aim; damage depends on the game` — `AEGIS: turns the camera frame each shot is taken from, without moving your view` |
| **Magic Bullet** | `Redirects hooked rays to a short segment around the target. Nearby cover, the game's shot path, and server validation can still prevent damage` |

---

## Movement Features (Cross-Game)
**Modules:** `movement/animation.rs`, `movement/teleport.rs`, `movement/mod.rs`

| Feature | Implementation |
|---------|----------------|
| **Fly** | `Space to ascend`, `Ctrl to descend`, `Vehicle fly` (sit in VehicleSeat), `Vehicle speed`, `Vehicle boost` (hold key), `Vehicle jump` (launch upward, no cooldown) |
| **Noclip** | `Walk through walls and objects`, `Hip height`, `No fall damage`, `Brakes before landing` |
| **Bunny Hop** | `Auto jump`, `Speed multiplier`, `Mode` (direction: movement/camera/character) |
| **Spiderman** | `Climb speed`, `Walk into walls to climb` |
| **Auto Jump** | `Infinite jump`, `Press Space in mid-air` |
| **Hip Height** | `Float height offset` |
| **Gravity** | Custom gravity multiplier |
| **No Fall Damage** | Negate fall damage |
| **Click Teleport** | `Lands on surface under cursor` |
| **Waypoints** | `Save key`, `TP key`, `Save position, teleport back` |
| **Void Hide** | `Teleports off map to avoid hits`, `Hold key to hide`, `Locked in place` |
| **Spinbot** | Modes: `Vertical loop`, `Circle (rises/falls)`, `Figure-eight`, `Flat circle` — `Radius`, `Height`, `Wave height`, `Spin speed` |
| **Orbit** | `Orbit around target`, `Radius`, `Height`, `Speed`, `Mode` (clockwise/return when off) |
| **Anti-Sit** | Prevent forced seating |
| **Desync** | `Hold key to freeze, release to unfreeze`, `Press once to start/stop`, `Timer auto-release`, `Ghost marker shows where others see you frozen`, `Others still hit frozen ghost` |
| **Fake Lag** | `Choke outgoing packets in bursts`, `WFP kernel block (needs admin)`, `Choke` = burst hold, `Recover` = gap between bursts |

---

## Utility Features (Cross-Game)
**Modules:** `utility/autoclicker.rs`, `utility/anti_afk.rs`, `utility/fps_unlocker.rs`, `utility/cosmetics.rs`, `utility/vc_bypass.rs`, `utility/desync.rs`, `utility/desync_wfp.rs`, `utility/btools.rs`

| Module | Features |
|--------|----------|
| **Autoclicker** | `Record/play click sequences`, `Toggle`, `CPS control`, `Sequence clear`, `Button recording` |
| **Anti-AFK** | Prevent idle disconnect |
| **FPS Unlocker** | Remove frame rate cap |
| **Cosmetics** | Skin/shader overrides, `AnimationOverride`, `EmoteOverride`, `NexusCape` |
| **VC Bypass** | Voice chat restriction bypass |
| **Desync** | Position desync (user-space) |
| **Desync WFP** | Kernel-level packet filter (WFP) |
| **BTools** | Building tools, `map parts are watched` |

---

## Visuals Features (Cross-Game)
**Modules:** `visuals/esp_cache.rs`, `visuals/hit_feedback.rs`, `visuals/mem_cams.rs`, `visuals/mesh_cams.rs`, `visuals/native_chams/*`, `visuals/chams.rs`

| Module | Features |
|--------|----------|
| **ESP Cache** | Threaded ESP data collection, `ESP cache thread already running`, `ESP data thread started/stopped` |
| **Hit Feedback** | Visual/audio hit confirmation |
| **Mem Cams** | Memory-based camera views, `mem_cams_skin_path` |
| **Mesh Cams** | 3D player model rendering in ESP |
| **Native Chams** | 22 shader modes (see main doc), GPU pipeline, `chams_gpu_render`, `per_part_wall_check` |
| **Chams** | Basic material override |

---

## World Features (Cross-Game)
**Module:** `world/mod.rs`

| Feature | Description |
|---------|-------------|
| **World Config** | `anti_fog`, `fog_start/end`, `brightness`, `fullbright`, `force_lighting`, `ambient_color`, `outdoor_ambient`, `clock_time`, `no_shadows`, `terrain`, `grass_length`, `water_transparency/color`, `atmosphere` (density/haze/glare/offset/color), `bloom` (intensity/size/threshold), `dof` (far/near/focus), `sunrays`, `sky` (faces/preset/sun/moon/stars/spin), `kill_post_fx`, `particle_nuker`, `look` (exposure/sky_tint/haze/tint/contrast/override) |

---

## Radar
**Module:** `radar` (Config: `RadarConfig`)

| Setting | Description |
|---------|-------------|
| `radius_px` | Radar display radius |
| `range_studs` | World detection range |
| `rotation_locked` | Fixed vs rotating |
| `show_teammates` | Team display |
| `show_bots` | NPC display |
| `show_names` | Name labels |
| `show_height` | Height indicator |
| `show_rings` | Distance rings |
| `show_walls` | Wall penetration view |
| `dot_size` | Blip size |
| `bg_opacity` | Background opacity |
| `pos_x/y` | Screen position |
| `enemy_color/team_color/self_color/wall_color` | Color scheme |

---

## Range Extender
**Module:** `range_extender`

| Feature | Description |
|---------|-------------|
| **Interaction Range** | Extended pickup/interact distance |
| **Attack Range** | Melee/projectile range increase |

---

## Sound ESP / Noise ESP
**Modules:** `sound_esp`, `noise_esp`

| Feature | Description |
|---------|-------------|
| **Sound ESP** | Audio event visualization (footsteps, gunshots, abilities) |
| **Noise ESP** | Sound-based player tracking through walls |

---

## Hit Feedback
**Module:** `hit_feedback`

| Feature | Description |
|---------|-------------|
| **Hit Markers** | Visual confirmation on damage |
| **Hit Sounds** | Audio confirmation |
| **Damage Numbers** | Floating damage text |

---

## Projectile ESP / Prompt ESP
**Modules:** `projectile_esp`, `prompt_esp`

| Module | Features |
|--------|----------|
| **Projectile ESP** | `Shows thrown grenades, placed gadgets (claymores, charges, cameras, drones) and the bomb and defuser, labelled by type`, `Include friendly gadgets` |
| **Prompt ESP** | Interaction prompts through walls |

---

## Aim State Filter
**Module:** `aim_state_filter`

| Feature | Description |
|---------|-------------|
| **State Filtering** | Filter targets by animation state (reloading, vaulting, stunned, etc.) |

---

## Configuration Persistence

| File | Purpose |
|------|---------|
| `config` (JSON/TOML) | Main configuration with `config_version` |
| `offsets/` | Cached signature scans for fast reload |
| `%APPDATA%/rivals_skins_journal.txt` | Skin change audit log |
| `animations_<place>.json` | Scanned animation data per game |
| `nexus.log` | Runtime diagnostics, hook counters, probe results |

---

## Hotkey System
**Config:** `HotkeyBindings` with `slots`

- Per-feature keybinds
- Multiple slots per feature
- Toggle / Hold modes
- Menu toggle key (`menu_tog`, `menu_toggle`)

---

## Performance / Interface Config

| Config | Options |
|--------|---------|
| **Performance** | Render optimization, thread pooling |
| **Interface** | Theme, colors, layout, `StreamerMode` (hide from OBS), `PlayerList`, `Hotkey panel`, `Toasts`, `Game HUD`, `Scoreboard`, `Snap` (reset positions) |

---

## Risk Summary by Module Category

| Category | Risk | Detection Vectors |
|----------|------|-------------------|
| **Kernel (WFP Fake Lag, Desync WFP)** | **CRITICAL** | Driver signatures, kernel callbacks, admin requirement |
| **Memory (RPM, Offsets)** | **HIGH** | OpenProcess monitoring, memory integrity |
| **Hooks (Raycast, Combat, VMT)** | **HIGH** | Function integrity checks, call stack analysis |
| **Desync (Position Freeze)** | **HIGH** | Server-side position validation, anti-exploit |
| **ESP/Chams (Overlay)** | **MEDIUM** | Render hook detection, overlay enumeration |
| **Movement (Fly, Noclip, TP)** | **MEDIUM-HIGH** | Server movement validation, anti-cheat heuristics |
| **Weapon Mods (Stats)** | **MEDIUM** | Server-side stat replication checks |
| **Skin Changer (Visual)** | **LOW** | Client-only, no server impact |
| **Utility (Auto-click, Anti-AFK)** | **LOW** | Input pattern analysis |

**Overall:** Run in VM with network isolation. Kernel components require admin and leave forensic artifacts.