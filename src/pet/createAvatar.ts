import type { AvatarAdapter, AvatarContext } from './types'

/**
 * 形象工厂：根据皮肤清单里的 avatar.type 选择渲染器。
 * 新增形象类型（例如 3D、静态图）只需在这里注册。
 */
export async function createAvatar(ctx: AvatarContext): Promise<AvatarAdapter> {
  switch (ctx.skin.avatar.type) {
    case 'live2d': {
      const { Live2DAdapter } = await import('./adapters/live2d')
      return new Live2DAdapter(ctx)
    }
    case 'sprite': {
      const { SpriteAdapter } = await import('./adapters/sprite')
      return new SpriteAdapter(ctx)
    }
    case 'static': {
      const { StaticAdapter } = await import('./adapters/static')
      return new StaticAdapter(ctx)
    }
    default:
      throw new Error(`未知的形象类型：${(ctx.skin.avatar as { type?: string }).type ?? '?'}`)
  }
}
