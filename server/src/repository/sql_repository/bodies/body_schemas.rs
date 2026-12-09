use std::{collections::HashMap, fmt::Debug};

use shared::warrior::body::{Body, body_part::{ALL_BODY_PARTS, OptionalBodyPart}};

use crate::repository::sql_repository::body_parts::{CreateBodyPartSchema, UpdateBodyPartSchema};


pub type CreateBodySchema = Vec<CreateBodyPartSchema>;

#[derive(Debug)]
pub struct UpdateBodySchema(pub HashMap<String, UpdateBodyPartSchema>);

impl From<&Body> for UpdateBodySchema {
    fn from(body: &Body) -> Self {
        let mut map = HashMap::new();
        for kind in ALL_BODY_PARTS.iter() {
            if let Some(body_part) = body.body_part(kind) {
                map.insert(body_part.uuid().to_string(), UpdateBodyPartSchema::from(body_part));
            }
        }

        UpdateBodySchema(map)
    }
}
