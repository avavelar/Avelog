import { app, BrowserWindow, clipboard, dialog, ipcMain, Menu, shell } from 'electron'
import fs from 'node:fs'
import path from 'node:path'
import type {
  ConnectionRequest,
  GroupInput,
  HostInput,
  KeyInput,
  ReadFileResult,
  SettingsInput,
  SnippetInput
} from '@shared/types'
import { IPC } from '@shared/ipc'
import type { ConnectionManager } from './connections'
import type { Store } from './store'
import type { DataDirInfo } from './paths'

interface IpcContext {
  store: Store
  connections: ConnectionManager
  getWindow: () => BrowserWindow | null
  dataDir: DataDirInfo
}

export function registerIpc({ store, connections, getWindow, dataDir }: IpcContext): void {
  const assertSender = (event: Electron.IpcMainInvokeEvent | Electron.IpcMainEvent): void => {
    const win = getWindow()
    if (!win || event.sender !== win.webContents) {
      throw new Error('Operação não autorizada.')
    }
  }

  ipcMain.handle(IPC.stateGet, (event) => {
    assertSender(event)
    return store.getPublicState()
  })

  ipcMain.handle(IPC.settingsSave, (event, input: SettingsInput) => {
    assertSender(event)
    return store.saveSettings(input ?? {})
  })

  ipcMain.handle(IPC.hostsSave, (event, input: HostInput) => {
    assertSender(event)
    return store.saveHost(input)
  })

  ipcMain.handle(IPC.hostsRemove, (event, id: string) => {
    assertSender(event)
    return store.removeHost(String(id))
  })

  ipcMain.handle(IPC.hostsDuplicate, (event, id: string) => {
    assertSender(event)
    return store.duplicateHost(String(id))
  })

  ipcMain.handle(IPC.hostsTouch, (event, id: string) => {
    assertSender(event)
    return store.touchHost(String(id))
  })

  ipcMain.handle(IPC.groupsSave, (event, input: GroupInput) => {
    assertSender(event)
    return store.saveGroup(input)
  })

  ipcMain.handle(IPC.groupsRemove, (event, id: string) => {
    assertSender(event)
    return store.removeGroup(String(id))
  })

  ipcMain.handle(IPC.keysSave, (event, input: KeyInput) => {
    assertSender(event)
    return store.saveKey(input)
  })

  ipcMain.handle(IPC.keysRemove, (event, id: string) => {
    assertSender(event)
    return store.removeKey(String(id))
  })

  ipcMain.handle(IPC.keysReadFile, async (event): Promise<ReadFileResult | null> => {
    assertSender(event)
    const win = getWindow()
    const options: Electron.OpenDialogOptions = {
      title: 'Selecionar chave privada',
      buttonLabel: 'Importar',
      properties: ['openFile'],
      filters: [
        { name: 'Chaves SSH', extensions: ['pem', 'key', 'ppk', 'openssh', 'txt'] },
        { name: 'Todos os arquivos', extensions: ['*'] }
      ]
    }
    const result = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options)
    if (result.canceled || !result.filePaths[0]) return null
    const filePath = result.filePaths[0]
    const stat = fs.statSync(filePath)
    if (stat.size > 2_000_000) throw new Error('O arquivo de chave é muito grande.')
    return {
      name: path.basename(filePath, path.extname(filePath)),
      content: fs.readFileSync(filePath, 'utf8')
    }
  })

  ipcMain.handle(IPC.snippetsSave, (event, input: SnippetInput) => {
    assertSender(event)
    return store.saveSnippet(input)
  })

  ipcMain.handle(IPC.snippetsRemove, (event, id: string) => {
    assertSender(event)
    return store.removeSnippet(String(id))
  })

  ipcMain.handle(IPC.connect, (event, request: ConnectionRequest) => {
    assertSender(event)
    return connections.connect(request, event.sender)
  })

  ipcMain.on(IPC.write, (event, id: string, data: string) => {
    assertSender(event)
    connections.write(String(id), String(data))
  })

  ipcMain.on(IPC.resize, (event, id: string, cols: number, rows: number) => {
    assertSender(event)
    connections.resize(String(id), Number(cols), Number(rows))
  })

  ipcMain.on(IPC.disconnect, (event, id: string) => {
    assertSender(event)
    connections.disconnect(String(id))
  })

  ipcMain.on(IPC.hostKeyResponse, (event, requestId: string, accept: boolean) => {
    assertSender(event)
    connections.respondHostKey(String(requestId), Boolean(accept))
  })

  ipcMain.handle(IPC.logStart, (event, connectionId: string) => {
    assertSender(event)
    return connections.startLog(String(connectionId))
  })

  ipcMain.handle(IPC.logStop, (event, connectionId: string) => {
    assertSender(event)
    return connections.stopLog(String(connectionId))
  })

  ipcMain.on(IPC.logReveal, (event, filePath: string) => {
    assertSender(event)
    if (typeof filePath === 'string' && filePath) connections.revealLog(filePath)
  })

  ipcMain.handle(IPC.logChooseDir, (event) => {
    assertSender(event)
    return connections.chooseLogDirectory()
  })

  ipcMain.handle(IPC.appInfo, (event) => {
    assertSender(event)
    return {
      version: app.getVersion(),
      dataDir: dataDir.dir,
      portable: dataDir.portable,
      logsDir: store.getLogsDir()
    }
  })

  ipcMain.handle(IPC.appOpenExternal, async (event, url: string) => {
    assertSender(event)
    try {
      const parsed = new URL(String(url))
      if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return
      await shell.openExternal(parsed.toString())
    } catch {
      // URL inválida: ignora
    }
  })

  ipcMain.handle(IPC.appShowDataFolder, async (event) => {
    assertSender(event)
    await shell.openPath(dataDir.dir)
  })

  ipcMain.handle(IPC.clipboardRead, (event) => {
    assertSender(event)
    return clipboard.readText()
  })

  ipcMain.on(IPC.clipboardWrite, (event, text: string) => {
    assertSender(event)
    clipboard.writeText(String(text ?? ''))
  })

  ipcMain.on(IPC.titleBar, (event, colors: { color?: string; symbolColor?: string }) => {
    assertSender(event)
    const win = getWindow()
    if (!win || process.platform !== 'win32') return
    try {
      win.setTitleBarOverlay({
        color: typeof colors?.color === 'string' ? colors.color : '#0b0e14',
        symbolColor: typeof colors?.symbolColor === 'string' ? colors.symbolColor : '#c3c9d4',
        height: 42
      })
    } catch {
      // overlay indisponível
    }
  })

  ipcMain.on(IPC.terminalMenu, (event, hasSelection: boolean) => {
    assertSender(event)
    const win = getWindow()
    if (!win) return
    const send = (action: string): void => {
      if (!event.sender.isDestroyed()) event.sender.send(IPC.evtTerminalAction, action)
    }
    const menu = Menu.buildFromTemplate([
      { label: 'Copiar', enabled: Boolean(hasSelection), click: () => send('copy') },
      { label: 'Colar', click: () => send('paste') },
      { type: 'separator' },
      { label: 'Selecionar tudo', click: () => send('selectAll') },
      { label: 'Limpar terminal', click: () => send('clear') }
    ])
    menu.popup({ window: win })
  })
}
