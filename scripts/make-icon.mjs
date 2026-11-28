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
    <linearGradient id="g" x1="64" y1="40" x2="456" y2="472" gradientUnits="userSpaceOnUse">
      <stop stop-color="#b3a8ff"/>
      <stop offset="0.5" stop-color="#7c6cff"/>
      <stop offset="1" stop-color="#3f7dff"/>
    </linearGradient>
    <linearGradient id="shine" x1="128" y1="64" x2="384" y2="448" gradientUnits="userSpaceOnUse">
      <stop stop-color="#ffffff" stop-opacity="0.22"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </linearGradient>
    <filter id="shadow" x="-20%" y="-20%" width="140%" height="140%">
      <feDropShadow dx="0" dy="14" stdDeviation="18" flood-color="#0b071f" flood-opacity="0.45"/>
    </filter>
  </defs>
  <rect x="40" y="40" width="432" height="432" rx="112" fill="url(#g)" filter="url(#shadow)"/>
  <rect x="40" y="40" width="432" height="432" rx="112" fill="url(#shine)"/>
  <rect x="41.5" y="41.5" width="429" height="429" rx="110.5" fill="none" stroke="#ffffff" stroke-opacity="0.22" stroke-width="3"/>
  <path d="M150 178 L228 256 L150 334" fill="none" stroke="#ffffff" stroke-width="34" stroke-linecap="round" stroke-linejoin="round"/>
  <rect x="268" y="306" width="112" height="36" rx="18" fill="#ffffff"/>
  <circle cx="384" cy="136" r="25" fill="#ffffff" fill-opacity="0.55"/>
</svg>
`

await mkdir(buildDir, { recursive: true })
const png = await sharp(Buffer.from(svg)).resize(256, 256).png().toBuffer()
await writeFile(pngPath, png)
const ico = await pngToIco(pngPath)
await writeFile(icoPath, ico)
console.log(`Ícone gerado: ${icoPath} (${ico.length} bytes)`)
