//! A month as a table: a row for each week, from Monday to Sunday.

use paperside_sdk::ui::canvas::{Canvas, Font, Rect, Style};
use paperside_sdk::ui::date::Date;
use paperside_sdk::ui::tokens::{radii, sizes, spacing};

const WEEKDAYS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];
const WEEK: i16 = WEEKDAYS.len() as i16;

pub struct Month<'a> {
    /// The day that is chosen, whose month is shown.
    pub chosen: Date,
    pub today: Date,
    /// The days that something is planned for.
    pub planned: &'a [u8],
    /// Of a touch on the first day. The others follow. Without one, something lies over it.
    pub value: Option<usize>,
}

impl Month<'_> {
    const HEADER: i16 = sizes::ICON;
    /// As high as a finger needs.
    const ROW: i16 = sizes::TOUCH;
    const PLATE: i16 = sizes::ICON;

    const fn first(&self) -> Date {
        Date { day: 1, ..self.chosen }
    }

    fn weeks(&self) -> i16 {
        (i16::from(self.first().weekday()) + i16::from(self.chosen.days()) + WEEK - 1) / WEEK
    }

    pub fn height(&self) -> i16 {
        Self::HEADER + self.weeks() * Self::ROW
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        // Seven fingers need all of the screen, and the numbers at its sides are still in line with the margins.
        let all = area.width + 2 * spacing::L;
        let width = all / WEEK;
        let left = area.x - spacing::L + (all - WEEK * width) / 2;
        let cell = |column: i16, y: i16, height: i16| Rect::new(left + column * width, y, width, height);
        // What is seen of a day is smaller, and in line with the margins.
        let middle = |place: Rect| {
            let (x, y) = (place.x + (place.width - Self::PLATE) / 2, place.y + (place.height - Self::PLATE) / 2);
            Rect::new(x, y, Self::PLATE, Self::PLATE)
        };
        let small = Style::new(Font::Footnote).centered();
        for (column, name) in (0..).zip(WEEKDAYS) {
            canvas.text(middle(cell(column, area.y, Self::HEADER)), name, small);
        }
        let top = area.y + Self::HEADER;
        for day in 1..=self.chosen.days() {
            let date = Date { day, ..self.chosen };
            let at = i16::from(self.first().weekday()) + i16::from(day) - 1;
            let place = cell(at % WEEK, top + at / WEEK * Self::ROW, Self::ROW);
            if let Some(value) = self.value {
                canvas.touchable(place, value + usize::from(day) - 1);
            }
            let is_today = date == self.today;
            let plate = middle(place);
            if is_today {
                canvas.fill(plate, radii::TILE);
            } else if day == self.chosen.day {
                canvas.stroke(plate, 2, radii::TILE);
            }
            let style = Style { bold: is_today, white: is_today, ..Style::new(Font::Body).centered() };
            let number = day.to_string();
            let height = canvas.text_height(&number, style, plate.width);
            canvas.text(Rect { y: place.y + (Self::ROW - height) / 2, height, ..plate }, &number, style);
            if self.planned.contains(&day) {
                let x = place.x + (width - spacing::XS) / 2;
                canvas.fill(Rect::new(x, plate.bottom() + spacing::XS / 2, spacing::XS, spacing::XS), 0);
            }
        }
    }
}
