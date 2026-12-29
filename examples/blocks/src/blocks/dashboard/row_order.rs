use nsh_core::prelude::*;

use super::sections::Section;

pub const ROW_HEIGHT: f32 = 53.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lift {
    from: usize,
    by: f32,
}

#[derive(Clone, Copy)]
pub struct RowOrder {
    rows: Signal<Vec<Section>>,
    lift: Signal<Option<Lift>>,
}

impl RowOrder {
    pub fn new(rows: Signal<Vec<Section>>) -> Self {
        Self { rows, lift: signal(None) }
    }

    pub fn grip(self, page: Vec<&'static str>, at: usize, handle: impl IntoElement) -> View {
        let drag = move |event: &ResponderEvent| {
            let by = event.gesture.delta.y.0;
            self.lift.set(Some(Lift { from: at, by }));
        };
        let length = page.len();
        view()
            .claim_touches(TouchClaim::on_start().ask(|request: &ClaimRequest| request.claim()))
            .keep_touches(true)
            .on_responder_grant(drag)
            .on_responder_move(drag)
            .on_responder_release(move |event: &ResponderEvent| {
                let to = landing(at, event.gesture.delta.y.0, length);
                self.lift.set(None);
                if to != at {
                    self.rows.update(|rows| move_row(rows, page[at], page[to]));
                }
            })
            .on_responder_terminate(move |_: &ResponderEvent| self.lift.set(None))
            .child(handle)
    }

    pub fn row(self, at: usize, length: usize, row: impl IntoElement) -> View {
        let lifted = move || self.lift.get().is_some_and(|lift| lift.from == at);
        view()
            .app_class(move || {
                Some(SharedString::from(match (self.lift.get().is_some(), lifted()) {
                    (_, true) => "relative z-10 bg-background opacity-80",
                    (true, false) => "relative z-0 transition-transform duration-200",
                    (false, false) => "relative z-0",
                }))
            })
            .translate_y(move || {
                DefiniteLength::from(px(self.lift.get().map_or(0.0, |lift| offset(lift, at, length))))
            })
            .child(row)
    }
}

fn landing(from: usize, by: f32, length: usize) -> usize {
    let last = length.saturating_sub(1) as f32;
    (from as f32 + by / ROW_HEIGHT).round().clamp(0.0, last) as usize
}

fn offset(lift: Lift, at: usize, length: usize) -> f32 {
    let to = landing(lift.from, lift.by, length);
    if at == lift.from {
        lift.by
    } else if lift.from < at && at <= to {
        -ROW_HEIGHT
    } else if to <= at && at < lift.from {
        ROW_HEIGHT
    } else {
        0.0
    }
}

fn move_row(rows: &mut Vec<Section>, id: &str, onto: &str) {
    let position = |id: &str| rows.iter().position(|row| row.id == id);
    if let (Some(from), Some(to)) = (position(id), position(onto)) {
        let row = rows.remove(from);
        rows.insert(to, row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lifted_row_lands_where_its_middle_is() {
        assert_eq!(landing(0, 20.0, 10), 0);
        assert_eq!(landing(0, 60.0, 10), 1);
        assert_eq!(landing(3, -500.0, 10), 0);
        assert_eq!(landing(8, 500.0, 10), 9);
    }

    #[test]
    fn the_rows_it_passes_make_room() {
        let lift = Lift { from: 1, by: 2.0 * ROW_HEIGHT };
        let offsets: Vec<f32> = (0..5).map(|at| offset(lift, at, 5)).collect();
        assert_eq!(offsets, [0.0, 106.0, -53.0, -53.0, 0.0]);
    }

    #[test]
    fn it_moves_over_the_row_it_lands_on() {
        let mut rows = super::super::sections::all();
        move_row(&mut rows, "1", "3");
        let ids: Vec<&str> = rows.iter().take(4).map(|row| row.id).collect();
        assert_eq!(ids, ["2", "3", "1", "4"]);
    }
}
