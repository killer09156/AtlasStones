//! Atlas Stones: craftable teleport stones for Starling/Sunrise.
//! Craft (8 cobblestone + 1 iron), place stones, right-click one with an
//! empty hand to teleport to the selected stone (no XP cost).
//! Sneak + right-click cycles the destination, showing the full list in
//! chat with the selection marked. Rename the nearest stone with
//! a renamed name tag: sneak + right-click the stone holding it (Arabic
//! names work). The block itself is declared
//! in data/atlasstones/sunrise/block/teleport_stone.json because the
//! code-side block registration form differs between Sunrise Nightly
//! (event.blocks.push) and Starling 0.9.3 (event.register).
use mod_api::{
    BlockMetadata, BreakBlockEvent, EntityPlaceEvent, Flow, HostBlockStates, HostSide, Hooks,
    InteractionResult, PlayerRef, RightClickBlockEvent, ServerHost, Text,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// `host.text_string` returns `Result<String, _>` in Sunrise Nightly but
/// plain `String` in Starling 0.9.3's older tree (device Compile error
/// E0599 on `.ok()`). This shim accepts both forms so the same source
/// compiles against either SDK.
trait TextStringResult {
    fn into_option_string(self) -> Option<String>;
}
impl TextStringResult for String {
    fn into_option_string(self) -> Option<String> {
        Some(self)
    }
}
impl<E> TextStringResult for Result<String, E> {
    fn into_option_string(self) -> Option<String> {
        self.ok()
    }
}

const MOD_ID: &str = "atlasstones";
const BLOCK_ID: &str = "atlasstones:teleport_stone";

#[derive(Clone, Debug)]
struct Stone {
    name: String,
    dimension: String,
    pos: [i32; 3],
}

impl Stone {
    fn key(&self) -> String {
        format!(
            "{}|{}|{}|{}",
            self.dimension, self.pos[0], self.pos[1], self.pos[2]
        )
    }
}

#[derive(Default)]
struct Mod {
    /// Per-player selected destination (uuid -> stone key). Set only by
    /// sneak-cycling; cleared after a successful teleport, so a plain
    /// click with no fresh selection means "take me back".
    selection: Mutex<HashMap<u128, String>>,
    /// Per-player last stone teleported FROM (uuid -> stone key). A
    /// plain click with no explicit selection returns there, so plain
    /// clicks ping-pong between two stones. Persisted to origins.txt
    /// beside the registry so the return trip survives restarts.
    last_origin: Mutex<HashMap<u128, String>>,
    /// In-memory union of the registry. Guards against a transient disk
    /// read failure returning empty and the next save overwriting the
    /// file with a single stone.
    cache: Mutex<Vec<Stone>>,
    /// Last handled stone interaction per player, for debouncing.
    /// `right_click_block` fires once per hand (main + off), so one tap
    /// arrives twice; without this, sneak-cycle advanced two steps per
    /// tap and, with two candidate destinations, toggled straight back —
    /// one stone (the first in the list) could never be selected.
    last_click: Mutex<HashMap<u128, Instant>>,
}

impl Mod {
    /// Registry = disk entries merged with the in-memory cache (union by
    /// dimension+position; disk name wins). Updates the cache.
    fn registry(&self, host: &dyn ServerHost) -> Vec<Stone> {
        let mut merged = load_stones(host);
        if let Ok(cache) = self.cache.lock() {
            for stone in cache.iter() {
                if !merged
                    .iter()
                    .any(|s| s.dimension == stone.dimension && s.pos == stone.pos)
                {
                    merged.push(stone.clone());
                }
            }
        }
        // Deterministic order (dimension, then position) so the cycle
        // order and chat list never depend on disk/cache merge order.
        merged.sort_by(|a, b| {
            a.dimension
                .cmp(&b.dimension)
                .then(a.pos.cmp(&b.pos))
        });
        if let Ok(mut cache) = self.cache.lock() {
            *cache = merged.clone();
        }
        merged
    }

    /// Save to disk and replace the cache with exactly these stones
    /// (so break/prune removals are not resurrected by the union).
    fn persist(&self, host: &dyn ServerHost, stones: &[Stone]) {
        save_stones(host, stones);
        if let Ok(mut cache) = self.cache.lock() {
            *cache = stones.to_vec();
        }
    }

    /// Last stone this player teleported from: memory first, then the
    /// persisted origins file (merged into memory).
    fn last_origin(&self, host: &dyn ServerHost, uuid: u128) -> Option<String> {
        let mut memory = self
            .last_origin
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(key) = memory.get(&uuid) {
            return Some(key.clone());
        }
        let disk = load_origins(host);
        let found = disk.get(&uuid).cloned();
        for (id, key) in disk {
            memory.entry(id).or_insert(key);
        }
        found
    }

    fn set_last_origin(&self, host: &dyn ServerHost, uuid: u128, key: String) {
        let mut merged = load_origins(host);
        if let Ok(memory) = self.last_origin.lock() {
            for (id, k) in memory.iter() {
                merged.insert(*id, k.clone());
            }
        }
        merged.insert(uuid, key);
        save_origins(host, &merged);
        if let Ok(mut memory) = self.last_origin.lock() {
            *memory = merged;
        }
    }

    fn clear_last_origin(&self, host: &dyn ServerHost, uuid: u128) {
        let mut merged = load_origins(host);
        if let Ok(memory) = self.last_origin.lock() {
            for (id, k) in memory.iter() {
                merged.insert(*id, k.clone());
            }
        }
        merged.remove(&uuid);
        save_origins(host, &merged);
        if let Ok(mut memory) = self.last_origin.lock() {
            *memory = merged;
        }
    }
}

fn stones_file(host: &dyn ServerHost) -> Option<PathBuf> {
    host.world_dir().map(|dir| {
        dir.join("sunrise-mod-data")
            .join(MOD_ID)
            .join("stones.txt")
    })
}

fn load_stones(host: &dyn ServerHost) -> Vec<Stone> {
    let Some(file) = stones_file(host) else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            Some(Stone {
                name: parts.next()?.to_string(),
                dimension: parts.next()?.to_string(),
                pos: [
                    parts.next()?.parse().ok()?,
                    parts.next()?.parse().ok()?,
                    parts.next()?.parse().ok()?,
                ],
            })
        })
        .collect()
}

fn save_stones(host: &dyn ServerHost, stones: &[Stone]) {
    let Some(file) = stones_file(host) else { return };
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut out = String::new();
    for s in stones {
        let name = s.name.replace(['\t', '\n', '\r'], " ");
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            name, s.dimension, s.pos[0], s.pos[1], s.pos[2]
        ));
    }
    let _ = std::fs::write(&file, out);
}

fn origins_file(host: &dyn ServerHost) -> Option<PathBuf> {
    host.world_dir().map(|dir| {
        dir.join("sunrise-mod-data")
            .join(MOD_ID)
            .join("origins.txt")
    })
}

/// Per-player return stone: one `uuid<TAB>dimension|x|y|z` line each.
fn load_origins(host: &dyn ServerHost) -> HashMap<u128, String> {
    let Some(file) = origins_file(host) else {
        return HashMap::new();
    };
    let Ok(text) = std::fs::read_to_string(&file) else {
        return HashMap::new();
    };
    text.lines()
        .filter_map(|line| {
            let (uuid, key) = line.split_once('\t')?;
            Some((uuid.parse().ok()?, key.to_string()))
        })
        .collect()
}

fn save_origins(host: &dyn ServerHost, origins: &HashMap<u128, String>) {
    let Some(file) = origins_file(host) else { return };
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut out = String::new();
    for (uuid, key) in origins {
        out.push_str(&format!("{uuid}\t{key}\n"));
    }
    let _ = std::fs::write(&file, out);
}

fn is_our_block(host: &dyn ServerHost, state: mod_api::BlockState) -> bool {
    host.block_states()
        .name(state.block())
        .map(|name| name == BLOCK_ID)
        .unwrap_or(false)
}

fn player_dimension(host: &dyn ServerHost, player: PlayerRef) -> Option<String> {
    player
        .level(host)
        .and_then(|level| level.dimension().id(host).map(|id| id.to_string()))
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, message: String) {
    let _ = player.tell(host, Text::literal(message));
}

/// Safe landing beside (or on top of) the target stone. Same-dimension
/// targets need two replaceable blocks; cross-dimension lands on top.
fn landing(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    from_dimension: &str,
    target: &Stone,
) -> Option<[f64; 3]> {
    let [x, y, z] = target.pos;
    if target.dimension != from_dimension {
        return Some([x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5]);
    }
    // Far stone in an unloaded chunk: block_state is None, safety checks
    // cannot run. Land on top, same as cross-dimension.
    if let Some(level) = player.level(host) {
        if level.block_state(host, target.pos).is_none() {
            return Some([x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5]);
        }
    }
    let level = player.level(host)?;
    let states = host.block_states();
    let free = |pos: [i32; 3]| -> bool {
        match level.block_state(host, pos) {
            Some(state) => states.replaceable(state).unwrap_or(false),
            None => false,
        }
    };
    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        if free([x + dx, y, z + dz]) && free([x + dx, y + 1, z + dz]) {
            return Some([(x + dx) as f64 + 0.5, y as f64, (z + dz) as f64 + 0.5]);
        }
    }
    if free([x, y + 1, z]) && free([x, y + 2, z]) {
        return Some([x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5]);
    }
    // No clear spot beside/above (e.g. a stone inside a house): land on
    // top of the stone anyway rather than refusing the teleport. The
    // player placed it there; a blocked destination must never look
    // like the stone is unreachable.
    Some([x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5])
}

/// Returns true only when the teleport actually happened.
fn teleport_to_stone(
    mod_: &Mod,
    host: &mut dyn ServerHost,
    player: PlayerRef,
    target: &Stone,
    returning: bool,
) -> bool {
    let Some(from_dimension) = player_dimension(host, player) else {
        return false;
    };
    if target.dimension == from_dimension {
        if let Some(level) = player.level(host) {
            // None = chunk unloaded (far stone), NOT proof the stone is
            // gone. Only prune when the block is loaded and is not ours.
            // (v0.1.1 pruned far stones here, leaving "only stone" behind.)
            let gone = match level.block_state(host, target.pos) {
                Some(state) => !is_our_block(host, state),
                None => false,
            };
            if gone {
                let mut stones = mod_.registry(host);
                stones.retain(|s| !(s.dimension == target.dimension && s.pos == target.pos));
                mod_.persist(host, &stones);
                tell(
                    host,
                    player,
                    format!("«{}» ما عاد موجود، حذفته من القائمة.", target.name),
                );
                return false;
            }
        }
    }
    let Some(pos) = landing(host, player, &from_dimension, target) else {
        tell(
            host,
            player,
            format!("«{}» — ما فيه مكان آمن للهبوط عنده.", target.name),
        );
        return false;
    };
    if player
        .entity()
        .teleport_to_level(host, &target.dimension, pos, None)
    {
        if returning {
            tell(host, player, format!("«{}» — رجوع ✨", target.name));
        } else {
            tell(host, player, format!("«{}» — انتقلت ✨", target.name));
        }
        true
    } else {
        tell(host, player, "فشل الانتقال، جرّب مرة ثانية.".to_string());
        false
    }
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        if !is_our_block(host, event.state) {
            return Flow::Continue;
        }
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let Some(dimension) = player_dimension(host, player) else {
            return Flow::Continue;
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let mut stones = self.registry(host);
        stones.retain(|s| !(s.dimension == dimension && s.pos == pos));
        let mut n = 1;
        while stones.iter().any(|s| s.name == format!("حجر {n}")) {
            n += 1;
        }
        let name = format!("حجر {n}");
        stones.push(Stone {
            name: name.clone(),
            dimension,
            pos,
        });
        self.persist(host, &stones);
        tell(host, player, format!("«{name}» ✓ سجلته"));
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if !is_our_block(host, event.state) {
            return Flow::Continue;
        }
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let Some(dimension) = player_dimension(host, player) else {
            return Flow::Continue;
        };
        let mut stones = self.registry(host);
        let before = stones.len();
        stones.retain(|s| !(s.dimension == dimension && s.pos == event.pos));
        if stones.len() != before {
            self.persist(host, &stones);
            tell(host, player, "حذفت الحجر من قائمة الانتقال.".to_string());
        }
        Flow::Continue
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let Some(player) = host.player(event.click.player) else {
            return Flow::Continue;
        };
        let sneaking = player.entity().is_crouching(host).unwrap_or(false);
        // Holding something: only sneak + a renamed item (e.g. a name tag
        // renamed on an anvil) is ours; it renames this stone. Anything
        // else keeps vanilla behaviour (placing blocks against the stone).
        let rename_to: Option<String> = match (sneaking, event.click.stack) {
            (true, Some(stack)) => host
                .hover_name(stack)
                .ok()
                .and_then(|text| host.text_string(&text).into_option_string())
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty()),
            _ => None,
        };
        if event.click.stack.is_some() && rename_to.is_none() {
            return Flow::Continue;
        }
        let Some(dimension) = player_dimension(host, player) else {
            return Flow::Continue;
        };
        // Clicked block must actually be a teleport stone.
        if let Some(level) = player.level(host) {
            let standing = match level.block_state(host, event.click.pos) {
                Some(state) => is_our_block(host, state),
                None => false,
            };
            if !standing {
                return Flow::Continue;
            }
        }
        // Debounce: one tap fires right_click_block once per hand, so the
        // same interaction arrives twice back-to-back. Handling both made
        // sneak-cycle step twice per tap (with 3 stones the first listed
        // destination was unreachable) and could re-trigger a teleport.
        // Ignore repeats from the same player within 400 ms.
        {
            let now = Instant::now();
            let mut last = self
                .last_click
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(prev) = last.get(&event.click.player) {
                if now.duration_since(*prev) < Duration::from_millis(400) {
                    *event.cancellation_result = InteractionResult::Success;
                    return Flow::Cancel;
                }
            }
            last.insert(event.click.player, now);
        }
        let mut stones = self.registry(host);
        let current = match stones
            .iter()
            .position(|s| s.dimension == dimension && s.pos == event.click.pos)
        {
            Some(i) => i,
            None => {
                // Standing stone missing from the registry (placed before
                // the mod was active, or pruned by the v0.1.1 far-stone
                // bug): register it now instead of ignoring the click.
                let mut n = 1;
                while stones.iter().any(|s| s.name == format!("حجر {n}")) {
                    n += 1;
                }
                let name = format!("حجر {n}");
                stones.push(Stone {
                    name: name.clone(),
                    dimension: dimension.clone(),
                    pos: event.click.pos,
                });
                self.persist(host, &stones);
                tell(
                    host,
                    player,
                    format!("«{name}» ✓ سجلته (كان غير مسجل)"),
                );
                stones.len() - 1
            }
        };
        *event.cancellation_result = InteractionResult::Success;
        if stones.len() < 2 && rename_to.is_none() {
            tell(
                host,
                player,
                format!(
                    "ما فيه حجر ثاني مسجل (المسجلة: {}). اصنع حجر ثاني (٨ حصى حول سبيكة حديد) وحطّه في مكان ثاني، وإذا حطيته من قبل اضغط عليه مرة عشان يتسجل.",
                    stones.len()
                ),
            );
            return Flow::Cancel;
        }
        let uuid = event.click.player;
        if let Some(name) = rename_to {
            let mut stones = self.registry(host);
            if let Some(stone) = stones
                .iter_mut()
                .find(|s| s.dimension == dimension && s.pos == event.click.pos)
            {
                stone.name = name.clone();
                self.persist(host, &stones);
                tell(host, player, format!("«{name}» ✓ صار اسم الحجر"));
            }
            return Flow::Cancel;
        }
        if sneaking {
            // Cycle destination among the other stones.
            let others: Vec<usize> = (0..stones.len()).filter(|&i| i != current).collect();
            let mut selection = self.selection.lock().unwrap_or_else(|e| e.into_inner());
            let prev = selection.get(&uuid).cloned();
            let next_index = match prev
                .as_ref()
                .and_then(|key| others.iter().position(|&i| &stones[i].key() == key))
            {
                Some(p) => others[(p + 1) % others.len()],
                None => others[0],
            };
            selection.insert(uuid, stones[next_index].key());
            drop(selection);
            // Show ONLY the selected destination, one line, exactly
            // «{name} ▶ الوجهة» (user request) — no stone list, no
            // «أنت هنا»/return lines, no dimension/distance. Logical
            // order is name-first (RTL reading order).
            let destination = format!("{} ▶ الوجهة", stones[next_index].name);
            let _ = player.action_bar(host, Text::literal(destination.clone()));
            tell(host, player, destination);
            return Flow::Cancel;
        }
        // Normal click priority:
        // 1. Explicit destination chosen by sneak-cycling since the
        //    last teleport.
        // 2. Return to the last stone teleported FROM (plain clicks
        //    ping-pong between two stones).
        // 3. Nearest other stone (first ever teleport, or the return
        //    stone is gone / is this stone).
        let selected = self
            .selection
            .lock()
            .ok()
            .and_then(|sel| sel.get(&uuid).cloned())
            .and_then(|key| stones.iter().find(|s| s.key() == key).cloned())
            .filter(|s| !(s.dimension == dimension && s.pos == event.click.pos));
        let (target, returning) = match selected {
            Some(target) => (target, false),
            None => {
                let origin = self
                    .last_origin(host, uuid)
                    .and_then(|key| stones.iter().find(|s| s.key() == key).cloned())
                    .filter(|s| !(s.dimension == dimension && s.pos == event.click.pos));
                match origin {
                    Some(target) => (target, true),
                    None => {
                        // No usable return stone: forget any stale one
                        // (broken/unregistered, or this very stone).
                        self.clear_last_origin(host, uuid);
                        let from = event.click.pos;
                        let nearest = stones
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| *i != current)
                            .min_by_key(|(_, s)| {
                                if s.dimension != dimension {
                                    i64::MAX
                                } else {
                                    let dx = (s.pos[0] - from[0]) as i64;
                                    let dy = (s.pos[1] - from[1]) as i64;
                                    let dz = (s.pos[2] - from[2]) as i64;
                                    dx * dx + dy * dy + dz * dz
                                }
                            })
                            .map(|(_, s)| s.clone())
                            .expect("at least two stones checked above");
                        (nearest, false)
                    }
                }
            }
        };
        let origin_key = stones[current].key();
        if teleport_to_stone(self, host, player, &target, returning) {
            // Remember where he left from, and clear the explicit
            // selection: the next plain click is the return trip.
            // Sneak-cycling after this overrides the destination again.
            self.set_last_origin(host, uuid, origin_key);
            if let Ok(mut selection) = self.selection.lock() {
                selection.remove(&uuid);
            }
        }
        Flow::Cancel
    }
}
