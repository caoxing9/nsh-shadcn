use super::*;

#[test]
fn every_class_of_every_style_is_known_to_nsh() {
    let mut unknown = Vec::new();
    for (name, part) in data::ALL {
        for (style, classes) in Style::ALL[1..].iter().zip(part) {
            for class in crate::cn::unknown_classes(classes) {
                unknown.push(format!("{} {name}: {class}", style.name()));
            }
        }
    }
    assert!(unknown.is_empty(), "classes NSH does not know:\n{}", unknown.join("\n"));
}

#[test]
fn names_are_shadcns_and_read_back() {
    let names: Vec<_> = Style::ALL.iter().map(|s| s.name()).collect();
    assert_eq!(names, ["new-york", "vega", "nova", "maia", "lyra", "mira", "luma", "rhea", "sera"]);
    for style in Style::ALL {
        assert_eq!(Style::from_name(style.name()), Some(style));
    }
    assert_eq!(Style::from_name("default"), None);
}

#[test]
fn new_york_is_the_default_and_draws_with_the_components_own_classes() {
    assert_eq!(Style::default(), Style::NewYork);
    assert_eq!(Style::NewYork.of("own", &data::BUTTON), "own");
}

#[test]
fn a_style_draws_with_its_own_string() {
    let at = |style: Style| style.of("", &data::BUTTON_SIZE_DEFAULT);
    assert!(at(Style::Vega).contains("h-9"));
    assert!(at(Style::Nova).contains("h-8"));
    assert!(at(Style::Mira).contains("h-7"));
    assert!(at(Style::Sera).contains("h-10"));
}
