"use client";

import { useEffect, useState } from "react";

import type { InteractionContext } from "@/features/editor/model/editor.types";

function createMutableValue<T>(initialValue: T) {
  let currentValue = initialValue;

  return {
    get: () => currentValue,
    set: (nextValue: T) => {
      currentValue = nextValue;
    },
  };
}

interface UseEditorInteractionStoreOptions {
  saving: boolean;
  onSave: (markdown: string) => void;
  onCancel?: () => void;
}

export function useEditorInteractionStore({
  saving,
  onSave,
  onCancel,
}: UseEditorInteractionStoreOptions) {
  const [interactionStore] = useState(() =>
    createMutableValue<InteractionContext>({
      saving,
      onSave,
      onCancel,
    }),
  );

  useEffect(() => {
    interactionStore.set({
      saving,
      onSave,
      onCancel,
    });
  }, [interactionStore, onCancel, onSave, saving]);

  return interactionStore.get;
}
