import { mkdir, writeFile } from 'node:fs/promises'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import sharp from 'sharp'
import pngToIco from 'png-to-ico'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const buildDir = resolve(root, 'build')
const pngPath = resolve(buildDir, 'icon.png')
const icoPath = resolve(buildDir, 'icon.ico')

const svg = `
<svg width="512" height="512" viewBox="0 0 512 512" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="tile" x1="72" y1="40" x2="448" y2="476" gradientUnits="userSpaceOnUse">
      <stop stop-color="#b9a8ff"/>
      <stop offset="0.5" stop-color="#7c6cff"/>
      <stop offset="1" stop-color="#3f7dff"/>
    </linearGradient>
    <linearGradient id="sheen" x1="96" y1="56" x2="392" y2="452" gradientUnits="userSpaceOnUse">
      <stop stop-color="#ffffff" stop-opacity="0.24"/>
      <stop offset="0.6" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
  </defs>
  <rect x="40" y="40" width="432" height="432" rx="110" fill="url(#tile)"/>
  <rect x="40" y="40" width="432" height="432" rx="110" fill="url(#sheen)"/>
  <rect x="41.5" y="41.5" width="429" height="429" rx="108.5" fill="none" stroke="#ffffff" stroke-opacity="0.2" stroke-width="3"/>
  <g transform="translate(37.532 55.388) scale(0.916)">
    <path d="M73 374L176 115C192 74 212 57 236 57H245C269 57 289 74 303 115L403 374Q384 381 365 374L254 115C253 109 248 105 243 104C241 102.7 239 102.7 237 104C232 105 227 109 226 115L110 374Q91 381 73 374Z" fill="#ffffff"/>
  </g>
</svg>
`

await mkdir(buildDir, { recursive: true })
const png = await sharp(Buffer.from(svg)).resize(256, 256).png().toBuffer()
await writeFile(pngPath, png)
const ico = await pngToIco(pngPath)
await writeFile(icoPath, ico)
console.log(`Ícone gerado: ${icoPath} (${ico.length} bytes)`)
