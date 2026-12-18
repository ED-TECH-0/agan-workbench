pub mod agent;
pub mod provider;
pub mod stage;
use provider::Client;
pub fn display(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            if c == '\n'
                || c == '\t'
                || (!c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
            {
                c.to_string()
            } else {
                c.escape_default().to_string()
            }
            .chars()
            .collect::<Vec<_>>()
        })
        .collect()
}
