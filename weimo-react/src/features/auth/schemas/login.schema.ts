import { z } from "zod";

export const loginSchema = z.object({
  username: z.string().trim().min(1, "请填写用户名"),
  password: z.string().min(1, "请填写密码"),
});

export type LoginFormValues = z.infer<typeof loginSchema>;
