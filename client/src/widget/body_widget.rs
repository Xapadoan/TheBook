use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::Widget};
use shared::warrior::body::{Body, body_part::{BodyPartKind, BodySide, OptionalBodyPart}};

use super::LimbWidget;

#[derive(Clone)]
pub struct BodyWidget<'a> {
    body: &'a Body,
    highlight_limb: Option<BodyPartKind>,
}

impl<'a> BodyWidget<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body, highlight_limb: None }
    }
    pub fn min_width() -> u16 {
        3 * LimbWidget::min_width()
    }
    pub fn min_height() -> u16 {
        5 * LimbWidget::min_height()
    }
    pub fn set_highlight_limb(&mut self, limb: Option<BodyPartKind>) {
        self.highlight_limb = limb;
    }
}


impl<'a> Widget for &BodyWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let mut border_styles: [Option<Style>; 10] = [None; 10];
        let selected_style = Style::default().fg(Color::Cyan);
        if let Some(limb) = &self.highlight_limb {
            match limb {
                BodyPartKind::Head => { border_styles[0] = Some(selected_style); },
                BodyPartKind::Torso => { border_styles[1] = Some(selected_style); },
                BodyPartKind::Arm(BodySide::Right) => { border_styles[2] = Some(selected_style); },
                BodyPartKind::Arm(BodySide::Left) => { border_styles[3] = Some(selected_style); },
                BodyPartKind::Hand(BodySide::Right) => { border_styles[4] = Some(selected_style); },
                BodyPartKind::Hand(BodySide::Left) => { border_styles[5] = Some(selected_style); },
                BodyPartKind::Leg(BodySide::Right) => { border_styles[6] = Some(selected_style); },
                BodyPartKind::Leg(BodySide::Left) => { border_styles[7] = Some(selected_style); },
                BodyPartKind::Foot(BodySide::Right) => { border_styles[8] = Some(selected_style); },
                BodyPartKind::Foot(BodySide::Left) => { border_styles[9] = Some(selected_style); },
                _ => {}
            }
        }
        let head_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Head).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[0],
        );
        let head_rect = Rect::new(
            area.x + LimbWidget::min_width(),
            area.y,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        head_card.render(head_rect, buf);

        let torso_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Torso).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height() * 2,
            border_styles[1],
        );
        let torso_rect = Rect::new(
            area.x + LimbWidget::min_width(),
            area.y + LimbWidget::min_height(),
            LimbWidget::min_width(),
            LimbWidget::min_height() * 2,
        );
        torso_card.render(torso_rect, buf);

        let right_arm_card = LimbWidget::new(
            self.body.body_part(
                &BodyPartKind::Arm(BodySide::Right)).as_ref(),
                LimbWidget::min_width(),
                LimbWidget::min_height(),
                border_styles[2],
            );
        let right_arm_rect = Rect::new(
            area.x,
            area.y + LimbWidget::min_height(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        right_arm_card.render(right_arm_rect, buf);

        let left_arm_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Arm(BodySide::Left)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[3],
        );
        let left_arm_rect = Rect::new(
            area.x + LimbWidget::min_width() * 2,
            area.y + LimbWidget::min_height(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        left_arm_card.render(left_arm_rect, buf);

        let right_hand_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Hand(BodySide::Right)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[4],
        );
        let right_hand_rect = Rect::new(
            area.x,
            area.y + LimbWidget::min_height() * 2,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        right_hand_card.render(right_hand_rect, buf);

        let left_hand_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Hand(BodySide::Left)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[5],
        );
        let left_hand_rect = Rect::new(
            area.x + LimbWidget::min_width() * 2,
            area.y + LimbWidget::min_height() * 2,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        left_hand_card.render(left_hand_rect, buf);

        let right_leg_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Leg(BodySide::Right)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[6],
        );
        let right_leg_rect = Rect::new(
            area.x + LimbWidget::min_width() / 2,
            area.y + LimbWidget::min_height() * 3,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        right_leg_card.render(right_leg_rect, buf);

        let left_leg_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Leg(BodySide::Left)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[7],
        );
        let left_leg_rect = Rect::new(
            area.x + 3 * LimbWidget::min_width() / 2,
            area.y + LimbWidget::min_height() * 3,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        left_leg_card.render(left_leg_rect, buf);

        let right_foot_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Foot(BodySide::Right)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[8],
        );
        let right_foot_rect = Rect::new(
            area.x + LimbWidget::min_width() / 2,
            area.y + LimbWidget::min_height() * 4,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        right_foot_card.render(right_foot_rect, buf);

        let left_foot_card = LimbWidget::new(
            self.body.body_part(&BodyPartKind::Foot(BodySide::Left)).as_ref(),
            LimbWidget::min_width(),
            LimbWidget::min_height(),
            border_styles[9],
        );
        let left_foot_rect = Rect::new(
            area.x + 3 * LimbWidget::min_width() / 2,
            area.y + LimbWidget::min_height() * 4,
            LimbWidget::min_width(),
            LimbWidget::min_height(),
        );
        left_foot_card.render(left_foot_rect, buf);
    }
}