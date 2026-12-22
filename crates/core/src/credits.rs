//! Who makes RattleYard and what it is based on: one place for the website's
//! About page and the app's Settings, so names and links are the same
//! everywhere.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person {
    pub name: &'static str,
    pub github: &'static str,
    /// GitHub login, as shown on the contributors page.
    pub login: &'static str,
}

/// In the order credited.
pub const PEOPLE: [Person; 1] = [Person {
    name: "Bigchaka02",
    github: "https://github.com/Bigchaka02",
    login: "Bigchaka02",
}];

/// The project RattleYard is a fork of, and its repository.
pub const BASED_ON: (&str, &str) = ("Rustyard", "https://github.com/rustyardorg/rustyard");

/// Said wherever the credit is.
pub const UNOFFICIAL: &str = "Unofficial: not affiliated with Anthropic or with Rustyard’s makers.";

/// The credit, the same on the website and in the app.
pub fn summary() -> String {
    format!(
        "RattleYard is made by {}. It is based on {} by Einar Holt, Mikkel Skretteberg and Oscar Westbye.",
        names(),
        BASED_ON.0
    )
}

/// "Ada, Grace and Linus", or the one name there is.
pub fn names() -> String {
    let names: Vec<&str> = PEOPLE.iter().map(|p| p.name).collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_credit_names_rattleyards_maker_and_the_project_it_is_based_on() {
        assert_eq!(
            summary(),
            "RattleYard is made by Bigchaka02. It is based on Rustyard by Einar Holt, Mikkel Skretteberg and Oscar Westbye."
        );
    }

    #[test]
    fn links_are_https_profiles() {
        for p in PEOPLE {
            assert!(p.github.starts_with("https://github.com/") && p.github.ends_with(p.login));
        }
    }
}
