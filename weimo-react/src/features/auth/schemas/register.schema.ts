import { z } from "zod";

export const registerSchema = z.object({
  username: z.string().trim().min(1, "请填写用户名"),
  nickname: z.string().trim().optional(),
  password: z.string().min(1, "请填写密码"),
});

export type RegisterFormValues = z.infer<typeof registerSchema>;
