pub(super) fn labeled_keys<const N: usize>(
    keys: [Option<String>; N],
    label: &str,
) -> Option<String> {
    let keys = combine_keys(keys);
    if keys.is_empty() {
        None
    } else {
        Some(format!("{} {}", keys, label))
    }
}

pub(super) fn combine_help_keys<const N: usize>(keys: [Option<String>; N]) -> String {
    join_keys(keys, " / ")
}

pub(super) fn combine_keys<const N: usize>(keys: [Option<String>; N]) -> String {
    join_keys(keys, "/")
}

pub(super) fn dock_keys(keys: &str) -> String {
    keys.replace(" / ", "/")
}

fn join_keys<const N: usize>(keys: [Option<String>; N], separator: &str) -> String {
    let mut unique = Vec::new();
    for key in keys.into_iter().flatten() {
        let key = key.trim().to_string();
        if !key.is_empty() && !unique.contains(&key) {
            unique.push(key);
        }
    }
    unique.join(separator)
}
