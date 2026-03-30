import { type Extension } from "@tiptap/core";
import { Mathematics } from "@tiptap/extension-mathematics";
import Placeholder from "@tiptap/extension-placeholder";
import { Table, TableCell, TableHeader, TableRow } from "@tiptap/extension-table";
import TaskItem from "@tiptap/extension-task-item";
import TaskList from "@tiptap/extension-task-list";
import { Markdown } from "@tiptap/markdown";
import StarterKit from "@tiptap/starter-kit";

import { SaveKeymap } from "@/features/editor/extensions/save-keymap";
import type { InteractionContext } from "@/features/editor/model/editor.types";

export function createEditorExtensions(options: {
  placeholder?: string;
  getInteraction: () => InteractionContext;
  extraExtensions?: Extension[];
}): Extension[] {
  return [
    StarterKit,
    Markdown.configure({
      markedOptions: { gfm: true },
    }),
    Mathematics.configure({
      katexOptions: { throwOnError: false },
    }),
    Table.configure({
      resizable: false,
    }),
    TableRow,
    TableHeader,
    TableCell,
    TaskList,
    TaskItem.configure({
      nested: true,
    }),
    Placeholder.configure({
      placeholder: options.placeholder ?? "",
    }),
    SaveKeymap.configure({
      getInteraction: options.getInteraction,
    }),
    ...(options.extraExtensions ?? []),
  ] as Extension[];
}
