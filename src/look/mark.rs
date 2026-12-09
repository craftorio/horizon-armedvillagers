//! The mark of a guard for its clients (design D1): the synced entity attachment `armed_villagers:guard_look`. The
//! server sets it on each guard and writes it only when its value changes, so a guard does not send a sync each
//! tick. It carries what a client cannot read itself: the guard's villager type, whether it is aggressive, and a
//! counter of the hits it landed (a client starts a swing when the counter changes), and what it wears and holds
//! (`worn`), which a client cannot read of another entity.

use std::sync::Mutex;

use super::worn::{self, Worn};
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityRef, Holder, ServerHost, Tag};

/// What a client is told of a guard.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuardLook {
    /// The villager type without its namespace (`plains`, `taiga`; a mod's type keeps its namespace).
    pub variant: String,
    /// `Mob.isAggressive`, as the server reads it.
    pub aggressive: bool,
    /// One more for each hit the guard lands.
    pub swings: u32,
    /// What it wears and holds.
    pub worn: Worn,
    /// Its face variant (`look::face::FACES`).
    pub face: String,
    /// Its meal (`rules::eat`): a client cannot read the use of another entity's item.
    pub eat: Eat,
}

/// A guard's meal as its clients see it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Eat {
    /// Not eating, or the meal was eaten: the pose blends back.
    #[default]
    None,
    Eating,
    /// A hit stopped the meal: the pose ends at once.
    Stopped,
}

impl Eat {
    fn byte(self) -> i8 {
        match self {
            Eat::None => 0,
            Eat::Eating => 1,
            Eat::Stopped => 2,
        }
    }

    fn of(b: i8) -> Eat {
        match b {
            1 => Eat::Eating,
            2 => Eat::Stopped,
            _ => Eat::None,
        }
    }
}

/// The villager type `minecraft:plains` as `plains`; a type of another namespace stays whole.
pub fn variant_of(villager_type: &str) -> String {
    villager_type
        .strip_prefix("minecraft:")
        .unwrap_or(villager_type)
        .to_owned()
}

pub fn encode(l: &GuardLook) -> Compound {
    let mut c = Compound::new();
    c.insert("Variant".into(), Tag::String(l.variant.as_str().into()));
    c.insert("Aggressive".into(), Tag::Byte(i8::from(l.aggressive)));
    c.insert("Swings".into(), Tag::Int(l.swings as i32));
    c.insert("Face".into(), Tag::String(l.face.as_str().into()));
    c.insert("Eat".into(), Tag::Byte(l.eat.byte()));
    worn::encode(&l.worn, &mut c);
    c
}

/// The look of `c`; a field that is missing or of another kind reads as its default.
pub fn decode(c: &Compound) -> GuardLook {
    let variant = match c.get(&"Variant".into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    };
    let aggressive = matches!(c.get(&"Aggressive".into()), Some(Tag::Byte(b)) if *b != 0);
    let swings = match c.get(&"Swings".into()) {
        Some(Tag::Int(n)) => *n as u32,
        _ => 0,
    };
    let text = |key: &str| match c.get(&key.into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    };
    let face = text("Face");
    let eat = match c.get(&"Eat".into()) {
        Some(Tag::Byte(b)) => Eat::of(*b),
        _ => Eat::None,
    };
    GuardLook {
        variant,
        aggressive,
        swings,
        worn: worn::decode(c),
        face,
        eat,
    }
}

/// The mark: synced to the clients that see the guard, not copied on death.
pub static LOOK: AttachmentType<GuardLook> = AttachmentType {
    namespace: "armed_villagers",
    name: "guard_look",
    default: GuardLook::default,
    codec: Some(AttachmentCodec {
        encode: |l| Ok::<_, AttachmentError>(encode(l)),
        decode: |c: &Compound| Ok(decode(c)),
    }),
    copy_on_death: false,
    sync: true,
};

/// The value to write, when `new` differs from what the guard carries (`old`); None when nothing changes.
pub fn change(old: Option<&GuardLook>, new: GuardLook) -> Option<GuardLook> {
    (old != Some(&new)).then_some(new)
}

/// Guards that landed a hit since the last level tick, by entity id, once for each hit.
static HITS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// `living_damage_post`: notes the attacker of a hit that took health, for the next level tick.
pub fn record_hit(attacker: u32) {
    if attacker != 0
        && let Ok(mut hits) = HITS.lock()
    {
        hits.push(attacker);
    }
}

/// How many hits guard `id` landed since the last level tick; takes them.
fn take_hits(id: u32) -> u32 {
    let Ok(mut hits) = HITS.lock() else { return 0 };
    let before = hits.len();
    hits.retain(|&a| a != id);
    (before - hits.len()) as u32
}

/// Drops the hits of attackers that are no guard of a level tick that ran.
pub fn clear_hits() {
    if let Ok(mut hits) = HITS.lock() {
        hits.clear();
    }
}

/// The variant of `list` guard `e` keeps under `tag`; when it has none, one chosen now and kept in a tag (a mod
/// cannot read the UUID: seeded from the id and the place, turned by `turn` so the choices are independent).
fn variant(
    host: &mut dyn ServerHost,
    e: EntityRef,
    tags: &[String],
    tag: &str,
    list: &[&'static str],
    turn: u32,
) -> &'static str {
    if let Some(v) = super::face::from_tags(tags.iter().map(String::as_str), tag, list) {
        return v;
    }
    let at = e.position(&*host).unwrap_or_default().map(|v| v.to_bits());
    let seed = u128::from(e.id()) << 96 ^ u128::from(at[0] ^ at[1].rotate_left(21) ^ at[2].rotate_left(42));
    let v = super::face::pick(seed.rotate_left(turn), list);
    let _ = e.add_tag(host, &format!("{tag}{v}"));
    v
}

/// Whether a guard is drawn with its weapon raised: the mob's aggressive flag is cleared by the goal that set it, so a
/// guard whose AI is off (`NoAI`) would keep a raised weapon for ever after its last fight.
pub fn fighting(aggressive_flag: bool, no_ai: bool) -> bool {
    aggressive_flag && !no_ai
}

/// Marks guard `e` with its type, its face, its aggression and its meal `eat`, and counts the hits it
/// landed. Writes only on a change.
pub fn update(host: &mut dyn ServerHost, e: EntityRef, eat: Eat) {
    let tags = e.tags(&*host).unwrap_or_default();
    use super::face::{FACE_TAG, FACES};
    let face = variant(host, e, &tags, FACE_TAG, &FACES, 0);
    let variant = host
        .merchant(e)
        .and_then(|m| m.villager_type(&*host))
        .map(|t| variant_of(&t))
        .unwrap_or_default();
    let mob = host.mob(e);
    let flag = mob.and_then(|m| m.is_aggressive(&*host)).unwrap_or(false);
    let no_ai = mob.and_then(|m| m.no_ai(&*host)).unwrap_or(false);
    let aggressive = fighting(flag, no_ai);
    let holder = Holder::Entity(e.id());
    let old = LOOK.get_existing(host, holder).ok().flatten();
    let swings = old.as_ref().map_or(0, |l| l.swings).wrapping_add(take_hits(e.id()));
    let new = GuardLook {
        variant,
        aggressive,
        swings,
        worn: worn::read(host, e),
        face: face.to_owned(),
        eat,
    };
    if let Some(value) = change(old.as_ref(), new) {
        let _ = LOOK.set(host, holder, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guard_with_no_ai_never_fights() {
        assert!(fighting(true, false));
        assert!(!fighting(true, true));
        assert!(!fighting(false, false));
    }

    fn look(variant: &str, aggressive: bool, swings: u32) -> GuardLook {
        GuardLook {
            variant: variant.to_owned(),
            aggressive,
            swings,
            worn: Worn::default(),
            face: "patch".to_owned(),
            eat: Eat::None,
        }
    }

    #[test]
    fn the_codec_keeps_the_look() {
        let l = look("taiga", true, 7);
        assert_eq!(decode(&encode(&l)), l);
        for eat in [Eat::None, Eat::Eating, Eat::Stopped] {
            let l = GuardLook {
                eat,
                ..look("snow", false, 1)
            };
            assert_eq!(decode(&encode(&l)), l);
        }
    }

    #[test]
    fn a_missing_field_reads_as_its_default() {
        let mut c = Compound::new();
        c.insert("Variant".into(), Tag::String("desert".into()));
        let mut want = look("desert", false, 0);
        want.face = String::new();
        assert_eq!(decode(&c), want);
        assert_eq!(decode(&Compound::new()), GuardLook::default());
    }

    #[test]
    fn only_a_change_is_written() {
        let old = look("plains", false, 2);
        assert_eq!(change(Some(&old), old.clone()), None);
        assert_eq!(
            change(Some(&old), look("plains", true, 2)),
            Some(look("plains", true, 2))
        );
        assert_eq!(
            change(Some(&old), look("plains", false, 3)),
            Some(look("plains", false, 3))
        );
        assert_eq!(change(None, old.clone()), Some(old));
    }

    #[test]
    fn the_type_loses_only_the_vanilla_namespace() {
        assert_eq!(variant_of("minecraft:snow"), "snow");
        assert_eq!(variant_of("mymod:bog"), "mymod:bog");
    }

    #[test]
    fn hits_are_counted_for_their_guard() {
        clear_hits();
        record_hit(5);
        record_hit(6);
        record_hit(5);
        record_hit(0);
        assert_eq!(take_hits(5), 2);
        assert_eq!(take_hits(5), 0);
        assert_eq!(take_hits(6), 1);
    }
}
