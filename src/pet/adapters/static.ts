import * as PIXI from 'pixi.js'
import type { AvatarAdapter, AvatarContext } from '../types'

/** 静态图渲染器：一张 PNG 也能当桌宠（兜底方案） */
export class StaticAdapter implements AvatarAdapter {
  readonly kind = 'static'
  private app: any = null
  private sprite: any = null

  constructor(private readonly ctx: AvatarContext) {}

  async mount(host: HTMLElement, size: { w: number; h: number }): Promise<void> {
    const app = new PIXI.Application({
      width: Math.max(1, size.w),
      height: Math.max(1, size.h),
      backgroundAlpha: 0,
      antialias: true,
      resolution: window.devicePixelRatio || 1,
      autoDensity: true
    })
    this.app = app
    host.appendChild(app.view as unknown as HTMLCanvasElement)

    const tex = PIXI.Texture.from(`${this.ctx.baseUrl}${this.ctx.skin.avatar.entry}`)
    await new Promise<void>((resolve, reject) => {
      if (tex.valid) return resolve()
      tex.baseTexture.once('loaded', () => resolve())
      tex.baseTexture.once('error', () => reject(new Error('静态图加载失败')))
    })

    const sprite = new PIXI.Sprite(tex)
    sprite.anchor.set(0.5, 1)
    this.sprite = sprite
    app.stage.addChild(sprite)

    // 呼吸：轻微上下浮动 + 缩放
    let t = 0
    app.ticker.add(() => {
      t += app.ticker.deltaMS / 1000
      const k = 1 + Math.sin(t * 1.6) * 0.012
      sprite.scale.y = sprite.scale.x * k
      sprite.y = app.renderer.screen.height * (1 + (this.ctx.skin.avatar.offsetY ?? 0)) + Math.sin(t * 1.6) * 1.5
    })

    this.layout()
  }

  private layout(): void {
    if (!this.app || !this.sprite) return
    const { width, height } = this.app.renderer.screen
    const scale = (height * (this.ctx.skin.avatar.scale ?? 1)) / (this.sprite.texture.height || 1)
    this.sprite.scale.set(scale)
    this.sprite.x = width / 2
    this.sprite.y = height * (1 + (this.ctx.skin.avatar.offsetY ?? 0))
  }

  resize(width: number, height: number): void {
    this.app?.renderer.resize(Math.max(1, width), Math.max(1, height))
    this.layout()
  }

  async play(): Promise<void> {
    /* 静态图无动作 */
  }

  expression(): void {
    /* 静态图无表情 */
  }

  destroy(): void {
    this.app?.destroy(true, { children: true })
    this.app = null
  }
}
