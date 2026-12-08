import { useEffect, useState } from 'react'
import { api } from '../api'
import './lyric.css'

interface Now {
  title?: string
  line?: string
  playing?: boolean
}

export default function Lyric(): React.ReactElement {
  const [now, setNow] = useState<Now>({})
  const [style, setStyle] = useState({
    bg: 'rgba(16,20,30,0.55)',
    color: '#ffffff',
    outline: '#000000',
    size: 20
  })

  useEffect(() => {
    const a = api()
    const applyCfg = (c: {
      lyricBg?: string
      lyricColor?: string
      lyricOutline?: string
      lyricSize?: number
    }): void => {
      setStyle({
        bg: c.lyricBg ?? 'rgba(16,20,30,0.55)',
        color: c.lyricColor ?? '#ffffff',
        outline: c.lyricOutline ?? '#000000',
        size: c.lyricSize ?? 20
      })
    }
    void a?.getConfig().then(applyCfg)
    const offCfg = a?.onConfig(applyCfg)
    const offNow = a?.onMusicNow((p) => setNow(p as Now))
    return () => {
      offCfg?.()
      offNow?.()
    }
  }, [])

  return (
    <div className="lyric-root">
      <div
        className="lyric-box"
        style={{
          background: style.bg,
          color: style.color,
          fontSize: style.size,
          textShadow: `0 0 4px ${style.outline}, 0 2px 6px ${style.outline}`
        }}
      >
        <span className="lyric-text">{now.line || (now.title ? '♪ ' + now.title : '♪ 本地音乐')}</span>
        <button className="lyric-close" onClick={() => window.close()} title="关闭">
          ✕
        </button>
      </div>
    </div>
  )
}
