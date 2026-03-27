export interface TokenDto {
  token: string;
  token_type: string;
}

export interface UserCreateInput {
  username: string;
  password: string;
  nickname?: string;
}

export interface UserLoginInput {
  username: string;
  password: string;
}

export interface UserProfile {
  username: string;
  hashed_password: string;
  nickname: string;
}
