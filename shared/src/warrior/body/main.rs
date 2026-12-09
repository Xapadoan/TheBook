use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::assault::common_traits::ReduceDamages;
use crate::equipment::protection::{CanWearProtection, OptionalMutableProtection, Protection, ProtectionKind};
use crate::stats::{StatKind, StatModifier};

use super::body_part::{
    BodyPart,
    BodyPartKind,
    BodySide,
    FingerName,
    OptionalBodyPart,
    OptionalMutableBodyPart,
    PROTECTABLE_BODY_PARTS,
};
use super::injury::Injuries;

pub trait HasBody {
    fn body(&self) -> &Body;
}

pub trait HasMutableBody: HasBody {
    fn body_mut(&mut self) -> &mut Body;
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Body {
    left_eye: Option<BodyPart>,
    right_eye: Option<BodyPart>,
    head: Option<BodyPart>,
    torso: Option<BodyPart>,
    left_hand: Option<BodyPart>,
    right_hand: Option<BodyPart>,
    left_arm: Option<BodyPart>,
    right_arm: Option<BodyPart>,
    left_foot: Option<BodyPart>,
    right_foot: Option<BodyPart>,
    left_knee: Option<BodyPart>,
    right_knee: Option<BodyPart>,
    left_leg: Option<BodyPart>,
    right_leg: Option<BodyPart>,
    genitals: Option<BodyPart>,
    left_thumb: Option<BodyPart>,
    right_thumb: Option<BodyPart>,
    left_pointer_finger: Option<BodyPart>,
    right_pointer_finger: Option<BodyPart>,
    left_middle_finger: Option<BodyPart>,
    right_middle_finger: Option<BodyPart>,
    left_ring_finger: Option<BodyPart>,
    right_ring_finger: Option<BodyPart>,
    left_pinky_finger: Option<BodyPart>,
    right_pinky_finger: Option<BodyPart>,
}

impl Body {
    pub fn new() -> Self {
        Self {
            left_eye: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Eye(BodySide::Left))),
            right_eye: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Eye(BodySide::Right))),
            head: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Head)),
            torso: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Torso)),
            left_hand: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Hand(BodySide::Left))),
            right_hand: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Hand(BodySide::Right))),
            left_arm: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Arm(BodySide::Left))),
            right_arm: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Arm(BodySide::Right))),
            left_foot: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Foot(BodySide::Left))),
            right_foot: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Foot(BodySide::Right))),
            left_knee: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Knee(BodySide::Left))),
            right_knee: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Knee(BodySide::Right))),
            left_leg: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Leg(BodySide::Left))),
            right_leg: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Leg(BodySide::Right))),
            genitals: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Genitals)),
            left_thumb: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Left, FingerName::Thumb))),
            right_thumb: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Right, FingerName::Thumb))),
            left_pointer_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Left, FingerName::PointerFinger))),
            right_pointer_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Right, FingerName::PointerFinger))),
            left_middle_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Left, FingerName::MiddleFinger))),
            right_middle_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Right, FingerName::MiddleFinger))),
            left_ring_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Left, FingerName::RingFinger))),
            right_ring_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Right, FingerName::RingFinger))),
            left_pinky_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Left, FingerName::PinkyFinger))),
            right_pinky_finger: Some(BodyPart::new(Uuid::new_v4(), BodyPartKind::Finger(BodySide::Right, FingerName::PinkyFinger))),
        }
    }
    pub fn from_body_parts(parts: Vec<BodyPart>) -> Self {
        let mut body = Self {
            head: None,
            left_eye: None, right_eye: None,
            torso: None,
            left_arm: None, right_arm: None,
            left_hand: None, right_hand: None,
            left_middle_finger: None, right_middle_finger: None,
            left_pinky_finger: None, right_pinky_finger: None,
            left_pointer_finger: None, right_pointer_finger: None,
            left_ring_finger: None, right_ring_finger: None,
            left_thumb: None, right_thumb: None,
            genitals: None,
            left_leg: None, right_leg: None,
            left_knee: None, right_knee: None,
            left_foot: None, right_foot: None,
        };

        for body_part in parts {
            match body_part.kind() {
                BodyPartKind::Head => body.head = Some(body_part),
                BodyPartKind::Eye(BodySide::Left) => body.left_eye = Some(body_part),
                BodyPartKind::Eye(BodySide::Right) => body.right_eye = Some(body_part),
                BodyPartKind::Torso => body.torso = Some(body_part),
                BodyPartKind::Arm(BodySide::Left) => body.left_arm = Some(body_part),
                BodyPartKind::Arm(BodySide::Right) => body.right_arm = Some(body_part),
                BodyPartKind::Hand(BodySide::Left) => body.left_hand = Some(body_part),
                BodyPartKind::Hand(BodySide::Right) => body.right_hand = Some(body_part),
                BodyPartKind::Finger(BodySide::Left, FingerName::MiddleFinger) => body.left_middle_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Right, FingerName::MiddleFinger) => body.right_middle_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Left, FingerName::PinkyFinger) => body.left_pinky_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Right, FingerName::PinkyFinger) => body.right_pinky_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Left, FingerName::PointerFinger) => body.left_pointer_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Right, FingerName::PointerFinger) => body.right_pointer_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Left, FingerName::RingFinger) => body.left_ring_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Right, FingerName::RingFinger) => body.right_ring_finger = Some(body_part),
                BodyPartKind::Finger(BodySide::Left, FingerName::Thumb) => body.left_thumb = Some(body_part),
                BodyPartKind::Finger(BodySide::Right, FingerName::Thumb) => body.right_thumb = Some(body_part),
                BodyPartKind::Genitals => body.genitals = Some(body_part),
                BodyPartKind::Leg(BodySide::Left) => body.left_leg = Some(body_part),
                BodyPartKind::Leg(BodySide::Right) => body.right_leg = Some(body_part),
                BodyPartKind::Knee(BodySide::Left) => body.left_knee = Some(body_part),
                BodyPartKind::Knee(BodySide::Right) => body.right_knee = Some(body_part),
                BodyPartKind::Foot(BodySide::Left) => body.left_foot = Some(body_part),
                BodyPartKind::Foot(BodySide::Right) => body.right_foot = Some(body_part),
            }
        }

        body
    }
}

impl OptionalMutableBodyPart for Body {
    fn body_part_mut(&mut self, body_part: &BodyPartKind) -> &mut Option<BodyPart> {
        match body_part {
            BodyPartKind::Genitals => &mut self.genitals,
            BodyPartKind::Eye(side) => match side {
                BodySide::Left => &mut self.left_eye,
                BodySide::Right => &mut self.right_eye,
            }
            BodyPartKind::Hand(side) => match side {
                BodySide::Left => &mut self.left_hand,
                BodySide::Right => &mut self.right_hand,
            }
            BodyPartKind::Arm(side) => match side {
                BodySide::Left => &mut self.left_arm,
                BodySide::Right => &mut self.right_arm,
            }
            BodyPartKind::Head => &mut self.head,
            BodyPartKind::Foot(side) => match side {
                BodySide::Left => &mut self.left_foot,
                BodySide::Right => &mut self.right_foot,
            },
            BodyPartKind::Knee(side) => match side {
                BodySide::Left => &mut self.left_knee,
                BodySide::Right => &mut self.right_knee,
            }
            BodyPartKind::Leg(side) => match side {
                BodySide::Left => &mut self.left_leg,
                BodySide::Right => &mut self.right_leg,
            }
            BodyPartKind::Torso => &mut self.torso,
            BodyPartKind::Finger(side, name) => match side {
                BodySide::Left => match name {
                    FingerName::Thumb => &mut self.left_thumb,
                    FingerName::PointerFinger => &mut self.left_pointer_finger,
                    FingerName::MiddleFinger => &mut self.left_middle_finger,
                    FingerName::RingFinger => &mut self.left_ring_finger,
                    FingerName::PinkyFinger => &mut self.left_pinky_finger
                },
                BodySide::Right => match name {
                    FingerName::Thumb => &mut self.right_thumb,
                    FingerName::PointerFinger => &mut self.right_pointer_finger,
                    FingerName::MiddleFinger => &mut self.right_middle_finger,
                    FingerName::RingFinger => &mut self.right_ring_finger,
                    FingerName::PinkyFinger => &mut self.right_pinky_finger
                }
            }
        }
    }
}

impl OptionalBodyPart for Body {
    fn body_part(&self, body_part: &BodyPartKind) -> &Option<BodyPart> {
        match body_part {
            BodyPartKind::Genitals => &self.genitals,
            BodyPartKind::Eye(side) => match side {
                BodySide::Left => &self.left_eye,
                BodySide::Right => &self.right_eye,
            }
            BodyPartKind::Hand(side) => match side {
                BodySide::Left => &self.left_hand,
                BodySide::Right => &self.right_hand,
            }
            BodyPartKind::Arm(side) => match side {
                BodySide::Left => &self.left_arm,
                BodySide::Right => &self.right_arm,
            }
            BodyPartKind::Head => &self.head,
            BodyPartKind::Foot(side) => match side {
                BodySide::Left => &self.left_foot,
                BodySide::Right => &self.right_foot,
            }
            BodyPartKind::Knee(side) => match side {
                BodySide::Left => &self.left_knee,
                BodySide::Right => &self.right_knee,
            }
            BodyPartKind::Leg(side) => match side {
                BodySide::Left => &self.left_leg,
                BodySide::Right => &self.right_leg,
            }
            BodyPartKind::Torso => &self.torso,
            BodyPartKind::Finger(side, name) => match side {
                BodySide::Left => match name {
                    FingerName::Thumb => &self.left_thumb,
                    FingerName::PointerFinger => &self.left_pointer_finger,
                    FingerName::MiddleFinger => &self.left_middle_finger,
                    FingerName::RingFinger => &self.left_ring_finger,
                    FingerName::PinkyFinger => &self.left_pinky_finger
                },
                BodySide::Right => match name {
                    FingerName::Thumb => &self.right_thumb,
                    FingerName::PointerFinger => &self.right_pointer_finger,
                    FingerName::MiddleFinger => &self.right_middle_finger,
                    FingerName::RingFinger => &self.right_ring_finger,
                    FingerName::PinkyFinger => &self.right_pinky_finger
                }
            }
        }
    }
}

impl ReduceDamages for Body {
    fn reduce_damages(&self, damages: u8) -> u8 {
        let mut final_damages = damages;
        for body_part_kind in PROTECTABLE_BODY_PARTS {
            if let Some(body_part) = self.body_part(&body_part_kind) {
                if let Some(protection) = body_part.protection() {
                    final_damages = protection.reduce_damages(final_damages);
                }
            }
        }
        final_damages
    }
}

impl StatModifier for Body {
    fn value(&self, stat: &StatKind) -> i8 {        
        let mut modifier = 0;
        for injury in self.injuries() {
            modifier += injury.value(stat);
        }
        for body_part_kind in PROTECTABLE_BODY_PARTS {
            if let Some(body_part) = self.body_part(&body_part_kind) {
                modifier += body_part.value(stat);
            }
        }
        modifier
    }
}

impl<T: HasMutableBody> CanWearProtection for T {
    fn can_wear_protection(&self, protection: &Protection) -> bool {
        match protection.kind() {
            ProtectionKind::Armlets => {
                self.body().body_part(&BodyPartKind::Arm(BodySide::Left)).is_some() ||
                self.body().body_part(&BodyPartKind::Arm(BodySide::Right)).is_some()
            },
            ProtectionKind::Boots => {
                self.body().body_part(&BodyPartKind::Foot(BodySide::Left)).is_some() ||
                self.body().body_part(&BodyPartKind::Foot(BodySide::Right)).is_some()
            },
            ProtectionKind::Breastplate |
            ProtectionKind::ChainMail |
            ProtectionKind::Gambeson => self.body().body_part(&BodyPartKind::Torso).is_some(),
            ProtectionKind::Gloves => {
                self.body().body_part(&BodyPartKind::Hand(BodySide::Left)).is_some() ||
                self.body().body_part(&BodyPartKind::Hand(BodySide::Right)).is_some()
            },
            ProtectionKind::Greaves => {
                self.body().body_part(&BodyPartKind::Leg(BodySide::Left)).is_some() ||
                self.body().body_part(&BodyPartKind::Leg(BodySide::Right)).is_some()
            },
            ProtectionKind::Helm => self.body().body_part(&BodyPartKind::Head).is_some()
        }
    }
}
