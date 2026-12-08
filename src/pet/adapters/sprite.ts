import type { AvatarAdapter, AvatarContext } from '../types'

/**
 * Q 版序列帧渲染器（预留）。
 * 与 Live2D 共用 SkinManifest，只是 avatar.type = "sprite"。
 *
 * 皮肤示例：
 *   { "avatar": { "type": "sprite", "entry": "atlas.json" },
 *     "states": { "idle": { "image": "idle.png", "frames": 4, "fps": 8, "loop": true } } }
 *
 * atlas.json 也可以直接写在 skin.json 的 states 里，entry 仅作占位。
 */
export class SpriteAdapter implements AvatarAdapter {
  readonly kind = 'sprite'
  private app: any = null
  private pixi: any = null
  private sprite: any = null
  private textures = new Map<string, any[]>()
  private current = ''
  private baseScale = 1

  constructor(private readonly ctx: AvatarContext) {}

  async mount(host: HTMLElement, size: { w: number; h: number }): Promise<void> {
    const PIXI = await import('pixi.js')
    this.pixi = PIXI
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

    const state = this.ctx.skin.states?.idle
    if (!state) throw new Error('sprite 皮肤缺少 idle 状态')
    const frames = await this.loadFrames(state.image, state.frames)
    const anim = new PIXI.AnimatedSprite(frames)
    anim.animationSpeed = state.fps / 60
    anim.loop = state.loop !== false
    anim.anchor.set(0.5, 1)
    this.sprite = anim
    app.stage.addChild(anim)
    anim.play()
    this.layout()
  }

  private async loadFrames(image: string, frames: number): Promise<any[]> {
    const PIXI = this.pixi
    const url = `${this.ctx.baseUrl}${image}`
    const base = PIXI.Texture.from(url)
    await new Promise<void>((resolve, reject) => {
      if (base.valid) return resolve()
      base.baseTexture.once('loaded', () => resolve())
      base.baseTexture.once('error', () => reject(new Error(`贴图加载失败：${url}`)))
    })

    const w = base.width / frames
    const h = base.height
    const list: any[] = []
    for (let i = 0; i < frames; i++) {
      list.push(new PIXI.Texture(base.baseTexture, new PIXI.Rectangle(i * w, 0, w, h)))
    }
    return list
  }

  private layout(): void {
    if (!this.app || !this.sprite) return
    const { width, height } = this.app.renderer.screen
    const src = this.sprite.textures[0]
    const scale = (height * (this.ctx.skin.avatar.scale ?? 1)) / src.height
    this.baseScale = scale
    this.sprite.scale.set(scale)
    this.sprite.x = width / 2
    this.sprite.y = height * (1 + (this.ctx.skin.avatar.offsetY ?? 0))
  }

  resize(width: number, height: number): void {
    this.app?.renderer.resize(Math.max(1, width), Math.max(1, height))
    this.layout()
  }

  async play(motion: string, loop = true): Promise<void> {
    const state = this.ctx.skin.states?.[motion]
    if (!state || !this.sprite) return
    if (this.current === motion) return
    this.current = motion
    const frames = await this.loadFrames(state.image, state.frames)
    this.sprite.textures = frames
    this.sprite.animationSpeed = state.fps / 60
    this.sprite.loop = loop && state.loop !== false
    this.sprite.play()
  }

  expression(): void {
    // Q 版表情通过不同 state 图实现，这里不需要额外处理
  }

  destroy(): void {
    this.app?.destroy(true, { children: true })
    this.app = null
    this.sprite = null
  }
}
