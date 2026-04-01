"use client";

import { useMutation, useQueryClient } from "@tanstack/react-query";

import { renameTag } from "@/features/workspace/tags/api/tag.service";
import { renameMemoTagInCache } from "@/features/workspace/memos/query/memo-cache";
import { invalidateWorkspace } from "@/features/workspace/query/invalidate-workspace";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";

interface RenameTagVariables {
  oldTag: string;
  newTag: string;
}

function remapSelectedTag(selectedTag: string, oldTag: string, newTag: string) {
  if (selectedTag === oldTag) {
    return newTag;
  }

  const oldPrefix = `${oldTag}/`;
  if (selectedTag.startsWith(oldPrefix)) {
    return `${newTag}${selectedTag.slice(oldTag.length)}`;
  }

  return selectedTag;
}

export function useRenameTagMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ oldTag, newTag }: RenameTagVariables) => renameTag(oldTag, newTag),
    onSuccess: (_data, { oldTag, newTag }) => {
      const { selectedTag, setSelectedTag } = useWorkspaceFilterStore.getState();
      const nextSelectedTag = remapSelectedTag(selectedTag, oldTag, newTag);

      if (nextSelectedTag !== selectedTag) {
        setSelectedTag(nextSelectedTag);
      }

      renameMemoTagInCache(queryClient, oldTag, newTag);

      invalidateWorkspace(queryClient, {
        memos: false,
        tagTree: true,
        stats: false,
      });
    },
  });
}
