#[derive(Clone, Debug, PartialEq)]
pub struct Visitors {
    pub desktop: Vec<f64>,
    pub mobile: Vec<f64>,
    pub total: Vec<f64>,
    pub days: Vec<String>,
}

pub fn last(days: usize) -> Visitors {
    let start = DESKTOP_AND_MOBILE.len().saturating_sub(days + 1);
    let kept = &DESKTOP_AND_MOBILE[start..];
    let column = |of: fn(&(u16, u16)) -> u16| kept.iter().map(|row| f64::from(of(row))).collect();
    Visitors {
        desktop: column(|row| row.0),
        mobile: column(|row| row.1),
        total: column(|row| row.0 + row.1),
        days: (start..DESKTOP_AND_MOBILE.len()).map(day_name).collect(),
    }
}

const MONTHS_FROM_APRIL: [(&str, usize); 3] = [("Apr", 30), ("May", 31), ("Jun", 30)];

fn day_name(since_april_first: usize) -> String {
    let mut day = since_april_first;
    for (month, length) in MONTHS_FROM_APRIL {
        if day < length {
            return format!("{month} {}", day + 1);
        }
        day -= length;
    }
    unreachable!("the data ends in June")
}

const DESKTOP_AND_MOBILE: [(u16, u16); 91] = [
    (222, 150), (97, 180), (167, 120), (242, 260), (373, 290), (301, 340), (245, 180), (409, 320),
    (59, 110), (261, 190), (327, 350), (292, 210), (342, 380), (137, 220), (120, 170), (138, 190),
    (446, 360), (364, 410), (243, 180), (89, 150), (137, 200), (224, 170), (138, 230), (387, 290),
    (215, 250), (75, 130), (383, 420), (122, 180), (315, 240), (454, 380), (165, 220), (293, 310),
    (247, 190), (385, 420), (481, 390), (498, 520), (388, 300), (149, 210), (227, 180), (293, 330),
    (335, 270), (197, 240), (197, 160), (448, 490), (473, 380), (338, 400), (499, 420), (315, 350),
    (235, 180), (177, 230), (82, 140), (81, 120), (252, 290), (294, 220), (201, 250), (213, 170),
    (420, 460), (233, 190), (78, 130), (340, 280), (178, 230), (178, 200), (470, 410), (103, 160),
    (439, 380), (88, 140), (294, 250), (323, 370), (385, 320), (438, 480), (155, 200), (92, 150),
    (492, 420), (81, 130), (426, 380), (307, 350), (371, 310), (475, 520), (107, 170), (341, 290),
    (408, 450), (169, 210), (317, 270), (480, 530), (132, 180), (141, 190), (434, 380), (448, 490),
    (149, 200), (103, 160), (446, 400),
];
