import { app } from 'electron'
import fs from 'node:fs'
import path from 'node:path'

export interface DataDirInfo {
  dir: string
  portable: boolean
}

function ensureWritable(dir: string): boolean {
  try {
    fs.mkdirSync(dir, { recursive: true })
    const probe = path.join(dir, '.write-test')
    fs.writeFileSync(probe, 'ok')
    fs.rmSync(probe, { force: true })
    return true
  } catch {
    return false
  }
}

/**
 * Portátil: os dados ficam em "AvelogData" ao lado do executável.
 * Empacotado (zip): idem. Em desenvolvimento: .dev-data na raiz do projeto.
 */
export function resolveDataDir(): DataDirInfo {
  if (!app.isPackaged) {
    const devDir = path.join(app.getAppPath(), '.dev-data')
    if (ensureWritable(devDir)) return { dir: devDir, portable: false }
    return { dir: app.getPath('userData'), portable: false }
  }

  const portableDir = process.env.PORTABLE_EXECUTABLE_DIR
  if (portableDir) {
    const dir = path.join(portableDir, 'AvelogData')
    if (ensureWritable(dir)) return { dir, portable: true }
  }

  const besideExe = path.join(path.dirname(process.execPath), 'AvelogData')
  if (ensureWritable(besideExe)) return { dir: besideExe, portable: true }

  return { dir: app.getPath('userData'), portable: false }
}

export function getLogsDir(defaultLogDir: string | null): string {
  if (defaultLogDir) {
    try {
      fs.mkdirSync(defaultLogDir, { recursive: true })
      return defaultLogDir
    } catch {
      // cai para Documentos
    }
  }
  return app.getPath('documents')
}
