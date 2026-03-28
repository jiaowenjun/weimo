import { Extension } from "@tiptap/core";

import type { InteractionContext } from "@/features/editor/model/editor.types";

export const SaveKeymap = Extension.create<{
  getInteraction: () => InteractionContext;
}>({
  name: "weimoSaveKeymap",
  addOptions() {
    return {
      getInteraction: () =>
        ({
          saving: false,
          onSave: () => {},
        }) satisfies InteractionContext,
    };
  },
  addKeyboardShortcuts() {
    return {
      "Mod-s": () => {
        const ctx = this.options.getInteraction();
        if (ctx.saving) return true;
        ctx.onSave(this.editor.getMarkdown());
        return true;
      },
      Escape: () => {
        const ctx = this.options.getInteraction();
        if (ctx.onEscape?.()) return true;
        if (!ctx.onCancel) return false;
        ctx.onCancel();
        return true;
      },
    };
  },
});
