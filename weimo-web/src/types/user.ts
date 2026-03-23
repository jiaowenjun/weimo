// 创建用户所需的信息
export interface UserCreate {
  username: string
  password: string
  nickname?: string
}

// 用户登录所需的信息
export interface UserLogin {
  username: string
  password: string
}

// 服务器返回的用户信息
export interface User {
  username: string
  hashed_password: string
  nickname: string
}
