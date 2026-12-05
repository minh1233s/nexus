# Nexus Cheat - Complete Feature Reconstruction

**Target:** `nexus.exe` (PE32+ x64 Windows GUI)  
**Engine:** Rust (eframe/egui, hyper, h2, rustls, draco-core)  
**Platform:** Roblox (multiple games supported)  
**Architecture:** Modular feature system with per-game probes, offset scanning, live memory reading

---

## Core Architecture

### Module Structure (from source paths)
```
nexus/
├── features/
│   ├── aimbot/           # targeting.rs, silentaim.rs
│   ├── combat/           # hitbox.rs, rapid_swing.rs, raycast_host.rs, raycast_silent.rs, wall_bang.rs, magic_bullet.rs
│   ├── games/            # 30+ game-specific modules
│   ├── movement/         # animation.rs, teleport.rs, mod.rs (fly, noclip, bhop, spiderman, orbit, void_hide)
│   ├── utility/          # autoclicker.rs, anti_afk.rs, fps_unlocker.rs, cosmetics.rs, vc_bypass.rs, desync.rs, desync_wfp.rs, btools.rs
│   ├── visuals/          # esp_cache.rs, hit_feedback.rs, mem_cams.rs, mesh_cams.rs, native_chams/ (chain, diag, fflag, flag_test, locator, present, probe, shader_probe, shader_score, auto_select, index_filter), chams.rs
│   └── world/            # mod.rs
├── render/
│   ├── app.rs            # main render loop, config save/load
│   ├── menu_full/        # aim.rs, game.rs, esp.rs, tools_chams.rs
│   ├── dex_ui.rs         # dev/explorer UI
│   ├── gpu_mesh.rs, gpu_mesh_v2.rs, gpu_shapes.rs
│   ├── esp_preview.rs, anim_preview.rs, avatar_3d.rs, asset_image.rs
│   ├── offset_finder/    # mod.rs, raycast.rs
│   └── vsync.rs
├── sdk/                  # instance.rs, cache.rs
├── utils/                # game_support/, cache.rs
└── dev/                  # dex_explorer.rs, remote_spy.rs, anim_scan.rs
```

---

## Global Configuration Structure

```rust
struct Config {
    config_version: u32,
    general: GeneralConfig,
    visuals: VisualsConfig,
    aimbot: AimbotConfig,
    triggerbot: TriggerbotConfig,
    camera_aim: CameraAimConfig,
    silent_aim: SilentAimConfig,
    viewport_aim: ViewportAimConfig,
    mouse_aim: MouseAimConfig,
    movement: MovementConfig,
    world: WorldConfig,
    camera: CameraConfig,
    interface: InterfaceConfig,
    performance: PerformanceConfig,
    hotkeys: HotkeyBindings,
    hotkey_bindings: HotkeyBindings,
    autoclicker: AutoclickerConfig,
    hitbox: HitboxConfig,
    anti_afk: AntiAfkConfig,
    vc_bypass: VcBypassConfig,
    rivals_no_recoil: RivalsNoRecoilConfig,
    rivals_no_spread: RivalsNoSpreadConfig,
    rivals_hitreg: RivalsHitregConfig,
    rivals_utilities: RivalsUtilitiesConfig,
    rivals_aim: RivalsAimConfig,
    rivals_movement: RivalsMovementConfig,
    desync: DesyncConfig,
    fake_lag: FakeLagConfig,
    cosmetics: CosmeticsConfig,
    blade_ball: BladeBallConfig,
    streamer: StreamerConfig,
    fps_unlocker: FpsUnlockerConfig,
    ninety_nine_days: NinetyNineDaysConfig,
    slayers2: Slayers2Config,
    blox_fruits: BloxFruitsConfig,
    freestyle_football: FreestyleFootballConfig,
    imposter: ImposterConfig,
    dandys_world: DandysWorldConfig,
    aegis: AegisConfig,
    prison_life: PrisonLifeConfig,
    tribes: TribesConfig,
    blitz: BlitzConfig,
    deadline: DeadlineConfig,
    operation_one: OperationOneConfig,
    counter_blox: CounterBloxConfig,
    aftermath: AftermathConfig,
    arsenal: ArsenalConfig,
    rapid_swing: RapidSwingConfig,
    rivals_rapid_fire: RivalsRapidFireConfig,
    rivals_skins: RivalsSkinsConfig,
    rivals_wraps: RivalsWrapsConfig,
    slime_game: SlimeGameConfig,
    slime_rapid_fire: SlimeRapidFireConfig,
    rob_it: RobItConfig,
    btools: BToolsConfig,
    radar: RadarConfig,
    range_extender: RangeExtenderConfig,
    sound_esp: SoundEspConfig,
    noise_esp: NoiseEspConfig,
    aim_state_filter: AimStateFilterConfig,
    hit_feedback: HitFeedbackConfig,
    projectile_esp: ProjectileEspConfig,
    prompt_esp: PromptEspConfig,
    geometry_dash: GeometryDashConfig,
    boxing_beta: BoxingBetaConfig,
    wall_bang: WallBangConfig,
    magic_bullet: MagicBulletConfig,
    phantom_forces: PhantomForcesConfig,
}
```

---

## Visuals / ESP Features

### Box ESP
- **BoxEsp** — 2D bounding boxes around players
- **Box style** — Corner / Filled / Outline variants
- **Box fill** — Opacity + color control
- **Box colour** — Team / Enemy / Self colors
- **Filters** — Hide dead, hide transparent, zombies mode

### Name Tags / Tracers / Health / Armour
- **NameTags** — Player names with distance
- **Tracers** — Lines from crosshair/viewport to target
- **HealthBars** — HP bars with custom colors
- **ArmourBars** — Armor/shield visualization
- **DistanceColors** — Color by distance gradient
- **TargetHighlight** — Highlight locked/aimed target
- **TeamCheck** — Filter teammates
- **HideDead** — Skip dead players
- **ShowBots** — Include NPCs/bots
- **ZombiesMode** — Special rendering for zombie modes
- **ScopeLine** — Sniper scope tracer line

### Chams (Material Overrides)
| Mode | Description |
|------|-------------|
| **Chams** | Basic material override |
| **MeshChams** | Full mesh replacement |
| **NativeChams** | Advanced shader-based (22+ modes) |

#### NativeChams Modes (u_mode 0-21, 99)
```
0  - Clean directional diffuse (Lambert)
1  - Lambert + Fresnel rim
2  - Cel Shading (hard bands)
3  - Outline (silhouette edge + shaded body)
4  - Rainbow (animated hue shift)
5  - Scanline (CS wash + travelling bands)
6  - Tron/Neon (grid lines, world-space)
7  - Ghost (edge only)
8  - Glow Filled (bright translucent fill)
9  - CS Glow (team wash + frame + halo)
10 - CS Pulse (breathing CS Glow)
11 - Flat unshaded (stencil outline base)
12 - Polished metal (metallic + roughness)
13 - Chrome studio (sky/horizon/floor env)
14 - Carbon fibre (woven pattern)
15 - Physically-based glass (Fresnel + specular)
16 - Flowing metal (dual-color sweep)
17 - World-position cosine cycling
18 - Grid (sharp neon XZ lines)
19 - Hard-banded diffuse + rim outline
20 - Self-emissive base (wall visibility)
21 - Dual-light diffuse + emissive + rim
99 - Debug / custom
```

#### NativeChams Parameters
- `chams_intensity` — 0-1 overall strength
- `chams_roughness` — 0=mirror, 1=frosted
- `chams_metallic` — 0-1 metalness
- `chams_wall_check` / `chams_wall_color` / `chams_wall_tolerance` — Behind-wall rendering
- `chams_live_style` — Animated style selector
- `chams_anim_speed` — Animation speed
- `chams_brightness` / `chams_bloom_glow` — Emissive boost
- `chams_secondary` — Secondary color for dual-tone modes
- `chams_gpu_render` — GPU-side rendering path
- `per_part_wall_check` — Per-mesh-part wall logic

### Camera / View Features
- **FreeCamera** — Detached spectator cam
- **MeshCams (3D)** — 3D player models in ESP
- **MemCams** — Memory-based camera views
- **Korblox** / **Headless** — Avatar part spoofing
- **HideFace** — Face texture removal

---

## Aimbot / Targeting

### Aim Assist
- **Enable** — Master toggle
- **Aim key** — Hold / Toggle
- **Prediction** — Auto lead calculation
- **Smoothing** — Human-like interpolation
- **FOV** — Targeting radius (0 = unlimited)
- **Target Lock** — Sticky lock-on with key
- **Lead Time** — Manual prediction offset
- **Target Bone** — Head / Torso / Nearest
- **Wall Check** — Los validation
- **Team Check** — Skip teammates
- **Visible Only** — Only target visible enemies
- **Always** — Ignore key requirement

### Silent Aim (Mouse)
- **Mouse silent aim** — Redirects raycasts without moving camera
- **For Da Hood / Hood Modded** — Changes where game thinks mouse points
- **Not for Phantom Forces or Rivals** (separate implementations)
- **FOV Circle** — Visual indicator

### Camera Aim
- **Camera aim** — Turns camera onto target
- **Viewport Aim** — Viewport-level redirect
- **Mouse-Move Aim** — Physical mouse movement (simpler, snappier)
- **Magic Bullet** — AEGIS: redirects camera frame per-shot without moving view

### Triggerbot
- **Triggerbot** — Auto-fire when crosshair on enemy
- **Wall Check** — Only through penetrable surfaces
- **Delay** — Reaction time simulation (ms)
- **Target Distance** — Max range

### Magic Bullet / Wall Bang
- **Wall Bang** — Shoot through walls
- **Ray Start** — Studs in front of camera for redirect origin
- **Reference Camera Fallback** — Fallback raycast source
- **Diagnostic Log** — Logs hook counters to nexus.log

---

## Movement Features

### Fly / Noclip
| Feature | Description |
|---------|-------------|
| **Fly mode** | Enable fly (Space=ascend, Ctrl=descend) |
| **Vehicle Fly** | Fly while seated in VehicleSeat |
| **Fly Speed** | Horizontal speed multiplier |
| **Vehicle Speed** | Vehicle-specific speed |
| **Vehicle Boost** | Hold key for burst speed |
| **Vehicle Jump** | Launch vehicle upward (no cooldown) |

### Speed / Jump
- **Bunny Hop** — Auto-jump on landing (speed multiplier)
- **Spiderman** — Wall climb (walk into walls)
- **Auto Jump** — Infinite mid-air jumps (Space)
- **Hip Height** — Float height offset
- **Gravity** — Custom gravity multiplier
- **No Fall Damage** — Negate fall damage

### Teleport / Waypoints
- **Click Teleport** — Teleport to cursor surface
- **Waypoints** — Save/load positions (Save key, TP key)
- **Void Hide** — Teleport off-map to avoid hits (hold key)

### Spinbot / Orbit
- **Spinbot** — Character rotation (mode: vertical loop, circle, figure-8, flat circle)
- **Orbit** — Orbit around target (radius, height, speed, mode)

### Anti-Sit / Desync / Fake Lag
- **Anti-Sit** — Prevent forced sitting
- **Desync** — Freeze local position (ghost marker shows server view)
- **Fake Lag** — Choke outgoing packets in bursts (WFP kernel block, needs admin)
  - `choke` — Burst hold duration
  - `recover` — Gap between bursts

### Rapid Swing / Combat Movement
- **Rapid Punch** — LMB rapid fire (stamina-aware)
- **Auto Dodge** — Q/E dodge on punch animation start
- **Auto Block** — Hold Space on incoming punch
- **Auto Power Punch** — R at 100% meter
- **Combat Speed** — Faster punch cooldown
- **Quicker Dodges** — Shorter dodge animations
- **Stamina Reserve** — Reserve threshold for offense/defense

---

## Game-Specific Modules (30+ Games)

### Rivals (Primary Focus)
| Module | Features |
|--------|----------|
| **rivals_rapid_fire** | Fire rate scale, no cooldown, auto-reload, fast ADS, infinite ammo, no flash, no suppression, stronger grenade throw, infinite stamina, speed boost, jump boost, tracer size |
| **rivals_no_recoil** | Vertical/horizontal recoil = 0 |
| **rivals_no_spread** | Barrel deviation = 0 |
| **rivals_weapon_mods** | Faster Aim, Fast Dash, Long Dash, Full/Minimal Aim Zoom, Fast Weapon Swap, Faster Walk |
| **rivals_ammo_esp** | Live ammo counter per weapon (FighterController hook) |
| **rivals_skin_changer** | Full skin system: model/icon/FX/icon-only modes, wrap changer, inventory scan, journal logging |
| **rivals_wrap_changer** | Equip any owned wrap, random wrap fix, texture folder mapping |
| **rivals_skin_model** | ViewModel tree diagnostic, skin definition parsing |
| **rivals_skin_journal** | `%APPDATA%/rivals_skins_journal.txt` logging |
| **rivals_skin_record** | Skin recording/playback |
| **rivals_recoil_probe** | Per-weapon recoil pattern scanning (~1 min/weapon) |
| **rivals_spread_probe** | Spread pattern mapping |
| **rivals_projectile_probe** | Projectile physics profiling |
| **rivals_utilities** | Tripmine ESP, ammo ESP, behavior helpers |

### Other Major Games

| Game | Modules | Key Features |
|------|---------|--------------|
| **Phantom Forces** | `phantom_forces` | Weapon mods, silent aim, wallbang |
| **AEGIS** | `aegis_bones`, `aegis_gun_mods`, `aegis_held`, `aegis_probe`, `aegis_records`, `aegis_life`, `aegis_magic_bullet` | Bomb ESP, dropped items, bullet lead, skip protected, live poser, rapid fire, fire rate mult, no recoil, full auto |
| **Blade Ball** | `blade_ball` | Auto parry, auto ability, spam click |
| **Blox Fruits** | `blox_fruits_energy`, `blox_fruits_observation`, `blox_fruits_probe`, `blox_fruits_weapon_mods`, `blox_fruits_aim_assist` | Infinite energy (Geppo/dash), observation haki, weapon mods, aim assist |
| **Counter Blox** | `counter_blox` | Fast equip, reload scale, anti-aim punch, bomb HUD, anti-smoke, weapon ESP, no scope blur, hostage ESP, skin changer |
| **Deadline** | `deadline_mods`, `deadline_probe` | No barrel deviation, steady aim, infinite stamina, speed/jump/grenade boost, no suppression, exact ammo, no flash, rapid fire scale, tracer size, clear smoke |
| **99 Nights** | `ninety_nine_days` | Animal/hostile/friendly NPC ESP, resources, crafting, chests, quests, entity names, survival HUD, kids tracker |
| **Slayers 2** | `slayers2_stats`, `slayers2_combat`, `slayers2_probe` | Combat stats, auto-block/dodge/punch, probe scanning |
| **Arsenal** | `arsenal` | Infinite ammo (curse-based), fast fire rate, auto (semi→full) |
| **Prison Life** | `prison_life_items`, `prison_life_guns`, `prison_life_player`, `prison_life_world` | Gun mods (auto fire, spread, radius, projectile count, range, max ammo), doors/cells, killfeed |
| **Tribes** | `tribes`, `tribes_probe` | 3v3 tribal combat features |
| **Blitz** | `blitz_hit_reveal`, `blitz_probe`, `blitz_weapon_mods` | Hit reveal, weapon mods |
| **Boxing Beta** | `boxing_combat`, `boxing_fight`, `boxing_probe` | Stamina, ultimate, power punch, rapid punch, reactions |
| **Dandy's World** | `dandys_world_esp`, `dandys_world_stats` | Monster/generator/ally ESP, auto skillcheck, fast decode, stealth/speed mult |
| **Imposter** | `imp_world`, `imp_probe` | Body/decoy ESP, crew/imposter counts, tasks, sabotage HUD |
| **Operation One** | `operation_one_mods` | Weapon modifications |
| **Aftermath** | `aftermath` | Post-apocalypse features |
| **Freestyle Football** | `freestyle_football` | Ball control, stamina, reach |
| **Rob It** | `rob_it` | Document/cash/valuable/key/misc ESP |
| **Slime Game** | `slime_gate_bypass`, `slime_rapid_fire` | Gate bypass, rapid fire |
| **Geometry Dash** | `geometry_dash` | Auto-play, Noclip |
| **CB (Counter Blox?)** | `cb_extras`, `cb_skins`, `cb_weapon_mods`, `cb_world` | Timer, defused, scope, crosshair, blur, hostage, skins, weapon mods |

---

## Combat / Weapon Mods (Universal)

| Feature | Description |
|---------|-------------|
| **Auto Reload** | Press R at 0 ammo |
| **Magic Bullet** | Redirects raycasts to target (damage game-dependent) |
| **Hitbox Expander** | Expand hitboxes (2.2+ studs reported to server) |
| **Hitbox Mod** | Visual hitbox display |
| **Rapid Fire** | Every weapon max fire rate |
| **Infinite Ammo** | Game's own infinite ammo curse (Arsenal only) |
| **Fast ADS** | Instant aim-down-sights |
| **Shotgun Pellets** | More pellets per shot |
| **No Flash** | Flashbang immunity |
| **No Suppression** | Suppression immunity |
| **See-through Smoke** | Smoke opacity = 0 |
| **Force Tracers** | All player shots draw tracers |
| **Infinite Stamina** | Sprint/jump no drain |
| **Speed Boost** | Walk/sprint multiplier |
| **Jump Boost** | Jump height multiplier |
| **Grenade Throw Strength** | Further throws |
| **Exact Ammo Count** | Precise mag check (hold R) |
| **Steady Aim** | Arm stamina never drains |
| **No Barrel Deviation** | Shots leave straight |
| **Recoil Multiplier** | 0 = no view movement |

---

## Utility / Quality of Life

| Feature | Description |
|---------|-------------|
| **Anti-AFK** | Prevent idle kick |
| **FPS Unlocker** | Unlock frame rate |
| **VC Bypass** | Voice chat bypass |
| **Auto Clicker** | Record/play click sequences, toggle, CPS control |
| **Streamer Mode** | Hide cheat visuals from stream |
| **Player List** | Custom player list overlay |
| **Hit Feedback** | Visual/audio hit confirmation |
| **Projectile ESP** | Thrown grenades, gadgets, bomb/defuser |
| **Prompt ESP** | Interaction prompts through walls |
| **Noise ESP** | Sound-based ESP |
| **Range Extender** | Interaction/attack range |
| **Sound ESP** | Audio visualization |
| **Radar** | 2D minimap with teammates/enemies/bots/names/height/rings/walls |
| **BTools** | Building tools (map parts watched) |
| **Cosmetics** | Skin/shader overrides |
| **Animation Override** | Custom animations |
| **Emote Override** | Custom emotes |
| **Nexus Cape** | Custom cape (removed from Rivals) |
| **Arsenal Skins** | Skin changer for Arsenal (removed) |

---

## Technical Implementation Details

### Offset System
- **Dynamic offset scanning** — Signature + pattern scanning at runtime
- **Offset persistence** — Saved to `offsets/` folder for fast reload
- **Key offsets** — HumanoidRootPart, Humanoid, Camera, ViewModel, FighterController, Weapon tables
- **Degraded mode** — Partial functionality when offsets missing

### Memory Access
- **External read-only** — OpenProcess + ReadProcessMemory
- **Separate overlay process** — Render overlay isolated from game
- **Instance caching** — SDK caches Roblox Instance hierarchy

### Hooking / Interception
- **Raycast hooks** — WorldRoot:Raycast interception (silent aim, wallbang, magic bullet)
- **Combat hooks** — Punch/dodge/block animation hooks (boxing, blade ball)
- **Network hooks** — Packet choke (fake lag), desync (WFP kernel filter)
- **VMT/VTable hooks** — Virtual method table detours

### Rendering
- **eframe/egui** — Immediate-mode GUI (Dear ImGui Rust port)
- **Custom shaders** — 22+ chams modes via GPU shader pipeline
- **3D ESP** — MeshCams, MemCams with world-space rendering
- **Avatar 3D preview** — In-menu character preview

### Configuration
- **Hot reload** — Config applied live
- **Profile system** — Named profiles with save/load
- **Auto-save on exit** — Config persisted on close
- **Hotkey bindings** — Per-feature keybinds with slots

### Logging / Diagnostics
- **nexus.log** — Hook counters, offset scans, probe results
- **Skin journal** — `%APPDATA%/rivals_skins_journal.txt`
- **Probe logs** — Per-weapon recoil/spread/projectile data
- **Diagnostic raycast logging** — Selection + shared-hook counters

---

## Security / Anti-Detection

| Mechanism | Implementation |
|-----------|----------------|
| **External memory** | No code injection, read-only RPM |
| **Overlay separation** | Separate render process |
| **Kernel WFP** | Fake lag uses Windows Filtering Platform (admin required) |
| **Desync isolation** | Local position freeze, ghost marker for visualization |
| **Streamer mode** | Visuals hidden from OBS/capture |
| **Config encryption** | Not observed (plaintext JSON/toml likely) |

---

## File Artifacts

| File | Purpose |
|------|---------|
| `nexus.exe` | Main executable |
| `offsets/` | Cached offset signatures |
| `rivals_skins_journal.txt` | Skin change log |
| `animations_<place>.json` | Scanned animation data |
| `nexus.log` | Runtime diagnostics |
| `config` files | Profile configs (likely JSON/TOML) |

---

## Risk Assessment

| Component | Risk Level | Notes |
|-----------|------------|-------|
| Kernel WFP (fake lag) | **HIGH** | Requires admin, kernel driver interaction |
| Memory reading | **MEDIUM** | OpenProcess detectable by anti-cheat |
| Raycast hooks | **HIGH** | Function detours in game process |
| Desync | **HIGH** | Position manipulation, server-side detection |
| Skin changer | **LOW-MED** | Client-side visual only |
| ESP/Chams | **MEDIUM** | Overlay injection, render hooks |
| Auto-clicker | **LOW** | Input simulation only |

**Recommendation:** Run in VM. This hooks system processes globally and uses kernel-level networking manipulation.