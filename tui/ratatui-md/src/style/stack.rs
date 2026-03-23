use ratatui::style::Style;

pub(crate) fn push_patched(stack: &mut Vec<Style>, patch: Style) {
    let current = stack.last().copied().unwrap_or_default();
    stack.push(current.patch(patch));
}

pub(crate) fn pop(stack: &mut Vec<Style>) {
    stack.pop();
}

pub(crate) fn with_patched<T>(
    stack: &mut Vec<Style>,
    patch: Style,
    f: impl FnOnce(&mut Vec<Style>) -> T,
) -> T {
    push_patched(stack, patch);
    let out = f(stack);
    pop(stack);
    out
}

