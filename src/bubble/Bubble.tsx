import { useEffect, useState } from 'react'
import { api } from '../api'
import { logError } from '../lib'
import './bubble.css'

export default function Bubble(): React.ReactElement | null {
  const [text, setText] = useState('')
  const [visible, setVisible] = useState(false)
  const [streaming, setStreaming] = useState(false)

  useEffect(() => {
    let timer: number | undefined

    function show(t: string, duration: number): void {
      setText(t)
      setStreaming(false)
      setVisible(true)
      window.clearTimeout(timer)
      timer = window.setTimeout(() => {
        setVisible(false)
        api()?.closeBubble()
      }, Math.max(1500, duration - 400))
    }

    const applyTheme = (c: { theme: string; accent: string }): void => {
      document.documentElement.dataset.theme = c.theme
      document.documentElement.style.setProperty('--accent', c.accent)
    }
    const a = api()
    void a?.getConfig().then(applyTheme)
    const offCfg = a?.onConfig(applyTheme)

    // 窗口可能比消息晚就绪，挂载时补取一次当前气泡
    void a
      ?.getBubble()
      .then((b) => {
        if (!b) return
        const left = b.duration - (Date.now() - b.at)
        if (left > 500) show(b.text, left)
      })
      .catch((error: unknown) => {
        void logError(`Could not restore current bubble: ${error instanceof Error ? error.message : String(error)}`)
      })

    const offB = a?.onBubble(({ text: t, duration }) => show(t, duration))
    const offS = a?.onBubbleStreamStart(() => {
      setStreaming(true)
      setText('…')
      setVisible(true)
      window.clearTimeout(timer)
    })
    const offC = a?.onBubbleChunk((t) => {
      setText((prev) => (prev === '…' ? t : prev + t))
    })
    const offE = a?.onBubbleStreamEnd(({ duration }) => {
      setStreaming(false)
      window.clearTimeout(timer)
      timer = window.setTimeout(() => {
        setVisible(false)
        api()?.closeBubble()
      }, Math.max(1500, duration - 400))
    })

    return () => {
      offB?.()
      offS?.()
      offC?.()
      offE?.()
      offCfg?.()
      window.clearTimeout(timer)
    }
  }, [])

  if (!text) return null

  return (
    <div className={`bubble-wrap ${visible ? 'on' : 'off'}`}>
      <div className="bubble-text">
        {text}
        {streaming && <span className="cursor">▍</span>}
      </div>
      <div className="bubble-tail" />
    </div>
  )
}
