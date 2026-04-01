export function appendMemoTag(tags: string[], tag: string) {
  return tags.includes(tag) ? tags : [...tags, tag];
}

export function replaceMemoTag(
  tags: string[],
  oldTag: string,
  newTag: string,
) {
  const index = tags.indexOf(oldTag);
  if (index === -1) {
    return tags;
  }

  const next = [...tags];
  next[index] = newTag;

  const seen = new Set<string>();

  return next.filter((tag) => {
    if (seen.has(tag)) {
      return false;
    }

    seen.add(tag);
    return true;
  });
}
