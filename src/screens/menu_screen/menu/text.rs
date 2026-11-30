use crate::screens::common::text::Title;

const LABEL: &str = "Game Title";
const SIZE: u16 = 64;

pub fn title() -> Title {
    Title::new(LABEL, SIZE)
}
