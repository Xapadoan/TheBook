use shared::{
    equipment::protection::OptionalMutableProtection,
    unique_entity::UniqueEntity,
    warrior::body::body_part::{BodyPart, BodyPartKind}
};
use uuid::Uuid;

use super::BodyPartKindColumnData;

#[derive(Debug)]
pub struct CreateBodyPartSchema {
    pub uuid: Uuid,
    pub warrior_uuid: Uuid,
    pub kind: BodyPartKindColumnData,
}
impl CreateBodyPartSchema {
    pub fn new(kind: &BodyPartKind, warrior_uuid: &Uuid) -> Self {
        Self {
            uuid: Uuid::new_v4(),
            warrior_uuid: warrior_uuid.clone(),
            kind: BodyPartKindColumnData(kind.clone()),
        }
    }
}

#[derive(Debug)]
pub struct UpdateBodyPartSchema {
    pub is_broken: i8,
    pub protection_uuid: Option<String>,
}
impl From<&BodyPart> for UpdateBodyPartSchema {
    fn from(value: &BodyPart) -> Self {
        Self {
            is_broken: value.is_broken() as i8,
            protection_uuid: value.protection().as_ref().and_then(|p| Some(p.uuid().to_string()))
        }
    }
}
