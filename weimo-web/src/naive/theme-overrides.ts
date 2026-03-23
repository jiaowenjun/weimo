import type { GlobalThemeOverrides } from 'naive-ui'

/**
 * Naive UI 与 weimo 自研样式边界：
 * - 使用 Naive：登录/注册/首页、顶栏、笔记列表（含 NEmpty/NSkeleton）、全局 Message/Dialog、MemoView 下拉等。
 * - 保持 .btn / .icon-btn：MdEditor、MemoView 页脚编辑/菜单触发器、SideBar、标签树等，避免与 REGRESSION「仅 .btn* 主/次 hover」冲突。
 *
 * 全局反馈：NMessageProvider（duration 与旧 toast 对齐，见 AppNaiveProvider）；删除确认 useDialog。
 *
 * 选型结论：NConfigProvider 与 color-*.css 对齐；主题 API（darkTheme）仅在 AppNaiveProvider 显式引入。
 */
/** 对应 color-theme.css `--theme40`（部分 Naive 派生色需字面量） */
const THEME40 = 'hsl(85, 80%, 50%)'
/** 对应 `--theme45` */
const THEME45 = 'hsl(85, 80%, 44%)'
/** 对应 `--theme50` */
const THEME50 = 'hsl(85, 80%, 38%)'

export const themeOverrides: GlobalThemeOverrides = {
  common: {
    primaryColor: THEME40,
    primaryColorHover: THEME45,
    primaryColorPressed: THEME50,
    primaryColorSuppl: THEME40,
    borderRadius: 'var(--radius-app-md)',
    borderRadiusSmall: 'var(--radius-app-sm)',
    fontSize: '14px',
    fontSizeMini: '12px',
    fontSizeTiny: '12px',
    fontSizeSmall: '13px',
    fontSizeMedium: '14px',
    fontSizeLarge: '15px',
    heightTiny: '24px',
    heightSmall: '28px',
    heightMedium: '34px',
    heightLarge: '38px',
  },
  Button: {
    heightMedium: '34px',
    heightSmall: '28px',
    fontSizeMedium: '14px',
    fontSizeSmall: '13px',
  },
  Input: {
    heightMedium: '34px',
    fontSizeMedium: '14px',
  },
  Form: {
    labelFontSizeTopMedium: '13px',
    labelHeightMedium: '20px',
    blankHeightMedium: '20px',
    feedbackPadding: '4px 0 0 2px',
    feedbackFontSizeMedium: '13px',
  },
  Alert: {
    padding: '10px 12px',
    fontSize: '13px',
    borderRadius: 'var(--radius-app-md)',
  },
  Skeleton: {
    borderRadius: 'var(--radius-app-md)',
  },
  Empty: {
    fontSizeMedium: 'var(--text-section)',
    textColor: 'var(--color-text)',
    extraTextColor: 'var(--color-text-label)',
    iconColor: 'var(--color-text-label)',
  },
}
