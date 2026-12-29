mod long_table;
mod measure;

use std::cmp::Reverse;

use long_table::{LongTable, Rows};
use measure::{Opening, median, open_repeatedly};
use nsh_app_nsh_shadcn_gallery::{App, pages};
use nsh_engine::Root;

const TIMES: usize = 15;
const ROW_COUNTS: [usize; 3] = [100, 1_000, 10_000];

fn main() {
    println!("| Page | Median (ms) | Views |\n|---|---:|---:|");
    let mut opened: Vec<(&str, Opening)> = pages::all()
        .iter()
        .map(|page| (page.title, median(open_repeatedly(Root::of::<App>(), page.id, TIMES))))
        .collect();
    opened.sort_by_key(|(_, opening)| Reverse(opening.time));
    for (title, opening) in &opened {
        print_row(title, opening);
    }
    println!("\n| Table | Median (ms) | Views |\n|---|---:|---:|");
    for rows in [Rows::TableBody, Rows::List] {
        for count in ROW_COUNTS {
            let page = rows.page(count);
            let opening = median(open_repeatedly(Root::of::<LongTable>(), &page, TIMES));
            print_row(&format!("{} of {count} rows", rows.name()), &opening);
        }
    }
}

fn print_row(name: &str, opening: &Opening) {
    println!("| {name} | {:.1} | {} |", opening.time.as_secs_f64() * 1000.0, opening.views);
}
