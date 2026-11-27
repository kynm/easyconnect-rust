interface CommentCard {
  name: string
  comment: string
}

const width = 800
const padding = 40
const lineHeight = 25
const bodyFont = '17px system-ui, sans-serif'

function wrap(context: CanvasRenderingContext2D, text: string, maxWidth: number) {
  const lines: string[] = []
  for (const paragraph of text.split(/\r?\n/)) {
    let line = ''
    for (const word of paragraph.split(/\s+/)) {
      const next = line ? `${line} ${word}` : word
      if (context.measureText(next).width <= maxWidth) {
        line = next
        continue
      }
      if (line) lines.push(line)
      line = ''
      for (const character of word) {
        if (context.measureText(line + character).width > maxWidth) {
          lines.push(line)
          line = ''
        }
        line += character
      }
    }
    lines.push(line)
  }
  return lines
}

export async function renderCommentImages(title: string, caption: string, students: CommentCard[]) {
  const pages: Blob[] = []
  let page: { name: string; lines: string[] }[] = []
  let height = 120

  const canvas = document.createElement('canvas')
  const context = canvas.getContext('2d')
  if (!context) throw new Error('Trình duyệt không thể tạo ảnh nhận xét.')

  async function render() {
    if (!context || !page.length) return
    canvas.width = width
    canvas.height = height
    context.fillStyle = '#ffffff'
    context.fillRect(0, 0, width, height)
    const header = context.createLinearGradient(0, 0, width, 0)
    header.addColorStop(0, '#1d4ed8')
    header.addColorStop(1, '#3b82f6')
    context.fillStyle = header
    context.fillRect(0, 0, width, 90)
    context.fillStyle = '#ffffff'
    context.font = 'bold 24px system-ui, sans-serif'
    context.fillText(title, padding, 40, width - 2 * padding)
    context.font = '15px system-ui, sans-serif'
    context.fillText(caption, padding, 68, width - 2 * padding)
    let top = 105
    for (const item of page) {
      const cardHeight = 65 + item.lines.length * lineHeight
      context.fillStyle = '#f1f5f9'
      context.fillRect(padding, top, width - 2 * padding, cardHeight - 12)
      context.fillStyle = '#1d4ed8'
      context.font = 'bold 19px system-ui, sans-serif'
      context.fillText(item.name, padding + 20, top + 27, width - 2 * (padding + 20))
      context.font = bodyFont
      context.fillStyle = '#0f172a'
      item.lines.forEach((line, index) => context.fillText(line, padding + 20, top + 52 + index * lineHeight))
      top += cardHeight
    }
    const blob = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, 'image/png'))
    if (!blob) throw new Error('Trình duyệt không thể tạo ảnh nhận xét.')
    pages.push(blob)
    page = []
    height = 120
  }

  for (const student of students) {
    context.font = bodyFont
    const lines = wrap(context, student.comment.trim() || 'Chưa có nhận xét', width - 2 * (padding + 20))
    const linesPerCard = 90
    for (let start = 0; start < lines.length; start += linesPerCard) {
      const segment = lines.slice(start, start + linesPerCard)
      const cardHeight = 65 + segment.length * lineHeight
      if (page.length >= 8 || height + cardHeight > 2800) await render()
      page.push({ name: start === 0 ? student.name : `${student.name} (tiếp)`, lines: segment })
      height += cardHeight
    }
  }
  await render()
  return pages
}
