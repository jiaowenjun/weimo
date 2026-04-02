import { beforeEach, describe, expect, it, vi } from "vitest";

import { renameTag } from "@/features/workspace/tags/api/tag.service";
import { apiClient } from "@/infra/http/api-client";

vi.mock("@/infra/http/api-client", () => ({
  apiClient: {
    get: vi.fn(),
    put: vi.fn(),
  },
}));

describe("tag.service", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("sends the structured rename payload expected by the latest API", async () => {
    vi.mocked(apiClient.put).mockResolvedValue({ data: "ok" });

    const result = await renameTag("work/rust", "work/backend");

    expect(result).toBe("ok");
    expect(apiClient.put).toHaveBeenCalledWith("/tag/work%7Crust", {
      new_tag: "work/backend",
    });
  });
});
