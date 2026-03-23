import { useDark } from '@vueuse/core'

/** 与 color-*.css 中 html.dark / html.light 配合；持久化到 localStorage */
export const isDark = useDark({
  storageKey: 'weimo-color-scheme',
  valueDark: 'dark',
  valueLight: 'light',
})
