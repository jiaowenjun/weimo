import { getCurrentUser } from "@/features/auth/api/auth.service";
import { memoService } from "@/features/workspace/memos/api/memo.service";

export { memoService as weimoMemoService } from "@/features/workspace/memos/api/memo.service";
export { memoService } from "@/features/workspace/memos/api/memo.service";
export { getWorkspaceStats as getStats } from "@/features/workspace/stats/api/stats.service";
export { getTagTree } from "@/features/workspace/tags/api/tag.service";

export const getMe = () => getCurrentUser();

export const searchMemos = (
  ...args: Parameters<typeof memoService.search>
) => memoService.search(...args);

export const getMemo = (...args: Parameters<typeof memoService.getOne>) =>
  memoService.getOne(...args);

export const getMemos = (...args: Parameters<typeof memoService.getMany>) =>
  memoService.getMany(...args);

export const createMemo = (...args: Parameters<typeof memoService.create>) =>
  memoService.create(...args);

export const updateMemo = (...args: Parameters<typeof memoService.update>) =>
  memoService.update(...args);

export const deleteMemo = (...args: Parameters<typeof memoService.remove>) =>
  memoService.remove(...args);
