import type { SkinManifest } from '../shared/types'

/** 所有形象渲染器的统一接口：Live2D / Q 版序列帧 / 静态图都实现它 */
export interface AvatarAdapter {
  readonly kind: string
  mount(host: HTMLElement, size: { w: number; h: number }): Promise<void>
  resize(width: number, height: number): void
  /** 播放逻辑动作名（idle / tap / nod / shake ...） */
  play(motion: string, loop?: boolean): Promise<void>
  /** 设定逻辑表情名（happy / sad / angry / surprised / neutral） */
  expression(name: string | null): void
  /** 预留：口型开合 0~1（实时字幕 / TTS 用） */
  lipSync?(value: number): void
  /** 预留：情绪驱动（后续接状态条） */
  setMood?(mood: string): void
  /** Live2D：视线看向画布内某点（CSS 坐标，相对画布左上角） */
  lookAt?(x: number, y: number): void
  /** 无校准值的导入模型：自动测量包围盒 */
  tryAutoCalibrate?(): void
  destroy(): void
}

export interface AvatarContext {
  skin: SkinManifest
  /** 皮肤资源根地址，如 /skins/xiaona/ */
  baseUrl: string
}
