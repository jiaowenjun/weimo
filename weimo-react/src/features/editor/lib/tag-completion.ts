import type { TagTree } from "@/features/workspace/model/workspace.types";

export interface TagCompletionSuggestion {
  label: string;
  fullTag: string;
  itemCount: number;
  hasChildren: boolean;
}

export interface TagCompletionSession {
  row: number;
  tokenStartCol: number;
  tokenEndCol: number;
  replaceStartCol: number;
  replaceEndCol: number;
  parentTag: string;
  currentPrefix: string;
  suggestions: TagCompletionSuggestion[];
}

export interface AcceptedTagCompletion {
  line: string;
  cursorCol: number;
}

export function sessionForCursor(
  meta: TagTree,
  lines: string[],
  cursorPos: [number, number],
): TagCompletionSession | null {
  const [row, rawCursorCol] = cursorPos;
  if (lines.length === 0 || row !== lines.length - 1) {
    return null;
  }

  const line = lines[row];
  if (line === undefined) {
    return null;
  }

  const cursorCol = Math.min(Math.max(rawCursorCol, 0), line.length);
  const tokenStartCol = findTokenStartCol(line, cursorCol);
  const tokenEndCol = findTokenEndCol(line, cursorCol);

  if (tokenStartCol === null || tokenStartCol >= tokenEndCol) {
    return null;
  }

  const token = line.slice(tokenStartCol, tokenEndCol);
  if (!token.startsWith("#")) {
    return null;
  }

  const bodyStartCol = tokenStartCol + 1;
  if (cursorCol < bodyStartCol) {
    return null;
  }

  const bodyBeforeCursor = line.slice(bodyStartCol, cursorCol);
  const split = splitParentAndPrefix(bodyBeforeCursor, bodyStartCol);
  if (!split) {
    return null;
  }

  const suffix = line.slice(cursorCol, tokenEndCol);
  const nextSeparator = suffix.indexOf("/");
  const replaceEndCol =
    cursorCol + (nextSeparator === -1 ? suffix.length : nextSeparator);

  const parentNode = findNode(meta, split.parentTag);
  if (!parentNode) {
    return null;
  }

  const suggestions = parentNode.children
    .filter((child) => getTagNodeLabel(child).startsWith(split.currentPrefix))
    .map<TagCompletionSuggestion>((child) => ({
      label: getTagNodeLabel(child),
      fullTag: child.tag,
      itemCount: child.item_count,
      hasChildren: child.children.length > 0,
    }));

  if (suggestions.length === 0) {
    return null;
  }

  if (
    cursorCol === replaceEndCol &&
    suggestions.length === 1 &&
    suggestions[0]?.label === split.currentPrefix &&
    !suggestions[0]?.hasChildren
  ) {
    return null;
  }

  return {
    row,
    tokenStartCol,
    tokenEndCol,
    replaceStartCol: split.replaceStartCol,
    replaceEndCol,
    parentTag: split.parentTag,
    currentPrefix: split.currentPrefix,
    suggestions,
  };
}

export function applySuggestion(
  line: string,
  session: TagCompletionSession,
  suggestion: TagCompletionSuggestion,
) {
  return [
    line.slice(0, session.replaceStartCol),
    suggestion.label,
    line.slice(session.replaceEndCol),
  ].join("");
}

export function acceptSuggestion(
  line: string,
  session: TagCompletionSession,
  suggestion: TagCompletionSuggestion,
): AcceptedTagCompletion {
  let nextLine = applySuggestion(line, session, suggestion);
  let cursorCol = appliedCursorCol(session, suggestion);

  if (suggestion.hasChildren) {
    if (nextLine.slice(cursorCol).startsWith("/")) {
      cursorCol += 1;
    } else {
      nextLine = `${nextLine.slice(0, cursorCol)}/${nextLine.slice(cursorCol)}`;
      cursorCol += 1;
    }
  }

  return {
    line: nextLine,
    cursorCol,
  };
}

export function acceptSpaceAfterTrailingSlash(
  line: string,
  session: TagCompletionSession,
): AcceptedTagCompletion | null {
  if (
    session.currentPrefix.length > 0 ||
    session.replaceStartCol !== session.replaceEndCol ||
    session.replaceStartCol === 0
  ) {
    return null;
  }

  const slashCol = session.replaceStartCol - 1;
  if (line.slice(slashCol, session.replaceStartCol) !== "/") {
    return null;
  }

  return {
    line: `${line.slice(0, slashCol)} ${line.slice(session.replaceStartCol)}`,
    cursorCol: session.replaceStartCol,
  };
}

export function appliedCursorCol(
  session: TagCompletionSession,
  suggestion: TagCompletionSuggestion,
) {
  return session.replaceStartCol + suggestion.label.length;
}

function findTokenStartCol(line: string, cursorCol: number) {
  const prefix = line.slice(0, cursorCol);
  for (let index = prefix.length - 1; index >= 0; index -= 1) {
    if (isWhitespace(prefix[index])) {
      const startCol = index + 1;
      return line.slice(startCol, cursorCol).startsWith("#") ? startCol : null;
    }
  }

  return prefix.startsWith("#") ? 0 : null;
}

function findTokenEndCol(line: string, cursorCol: number) {
  for (let index = cursorCol; index < line.length; index += 1) {
    if (isWhitespace(line[index])) {
      return index;
    }
  }

  return line.length;
}

function splitParentAndPrefix(bodyBeforeCursor: string, bodyStartCol: number) {
  if (bodyBeforeCursor.length === 0) {
    return {
      parentTag: "",
      currentPrefix: "",
      replaceStartCol: bodyStartCol,
    };
  }

  const slashIndex = bodyBeforeCursor.lastIndexOf("/");
  const parentTag =
    slashIndex === -1 ? "" : bodyBeforeCursor.slice(0, slashIndex);
  const currentPrefix =
    slashIndex === -1
      ? bodyBeforeCursor
      : bodyBeforeCursor.slice(slashIndex + 1);

  if (
    parentTag.length > 0 &&
    parentTag.split("/").some((segment) => segment.length === 0)
  ) {
    return null;
  }

  return {
    parentTag,
    currentPrefix,
    replaceStartCol: bodyStartCol + bodyBeforeCursor.length - currentPrefix.length,
  };
}

function findNode(node: TagTree, path: string): TagTree | null {
  if (path.length === 0) {
    return node;
  }

  let current: TagTree | null = node;
  for (const segment of path.split("/")) {
    if (!current || segment.length === 0) {
      return null;
    }

    current =
      current.children.find((child) => getTagNodeLabel(child) === segment) ?? null;
  }

  return current;
}

function getTagNodeLabel(node: TagTree) {
  return node.label || node.tag.split("/").at(-1) || "";
}

function isWhitespace(value: string | undefined) {
  return value !== undefined && /\s/u.test(value);
}
