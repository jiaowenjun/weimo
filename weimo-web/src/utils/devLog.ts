/** 仅在开发环境输出，减少生产 console 噪音 */
export function devDebug(...args: unknown[]) {
  if (import.meta.env.DEV) {
    console.debug(...args)
  }
}
