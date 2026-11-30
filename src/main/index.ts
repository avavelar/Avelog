import { app, BrowserWindow, Menu, shell } from 'electron'
import path from 'node:path'
import { ConnectionManager } from './connections'
import { registerIpc } from './ipc'
import { resolveDataDir } from './paths'
import { Store } from './store'

// Evita que o app encerre com EPIPE caso o terminal que o iniciou seja fechado.
for (const stream of [process.stdout, process.stderr]) {
  stream?.on('error', () => undefined)
}

app.setName('Avelog')
app.setAppUserModelId('com.avelog.app')

const dataDir = resolveDataDir()
app.setPath('userData', dataDir.dir)

let mainWindow: BrowserWindow | null = null
let store: Store | null = null
let connections: ConnectionManager | null = null

const gotLock = app.requestSingleInstanceLock()
if (!gotLock) {
  app.quit()
} else {
  app.on('second-instance', () => {
    if (!mainWindow) return
    if (mainWindow.isMinimized()) mainWindow.restore()
    mainWindow.show()
    mainWindow.focus()
  })

  app.whenReady().then(() => {
    store = new Store(dataDir.dir)
    connections = new ConnectionManager(store, () => mainWindow)

    registerIpc({
      store,
      connections,
      getWindow: () => mainWindow,
      dataDir
    })

    Menu.setApplicationMenu(null)
    createWindow()

    // A janela já começou a carregar; a importação de ~/.ssh roda em seguida,
    // antes de o renderer pedir o estado, para a lista já vir atualizada.
    try {
      store.importSshKeys()
    } catch (error) {
      console.error('Não foi possível importar chaves de ~/.ssh:', error)
    }
  })

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow()
  })
}

function createWindow(): void {
  const iconPath = app.isPackaged
    ? path.join(process.resourcesPath, 'icon.ico')
    : path.join(app.getAppPath(), 'build', 'icon.ico')

  mainWindow = new BrowserWindow({
    width: 1440,
    height: 900,
    minWidth: 1020,
    minHeight: 640,
    show: false,
    backgroundColor: '#0b0e14',
    title: 'Avelog',
    icon: iconPath,
    titleBarStyle: 'hidden',
    titleBarOverlay: {
      color: '#0b0e14',
      symbolColor: '#c3c9d4',
      height: 42
    },
    webPreferences: {
      preload: path.join(__dirname, '../preload/index.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false,
      spellcheck: false
    }
  })

  mainWindow.on('ready-to-show', () => {
    mainWindow?.show()
  })

  const senderId = mainWindow.webContents.id

  mainWindow.webContents.on('did-start-loading', () => {
    connections?.disconnectBySender(senderId, 'Interface recarregada.')
  })

  mainWindow.webContents.on('destroyed', () => {
    connections?.disconnectBySender(senderId, 'Interface encerrada.')
  })

  mainWindow.on('closed', () => {
    mainWindow = null
  })

  mainWindow.webContents.setWindowOpenHandler(({ url }) => {
    if (url.startsWith('https://') || url.startsWith('http://')) {
      void shell.openExternal(url)
    }
    return { action: 'deny' }
  })

  mainWindow.webContents.on('will-navigate', (event, url) => {
    const devUrl = process.env.ELECTRON_RENDERER_URL
    if (devUrl && url.startsWith(devUrl)) return
    event.preventDefault()
  })

  if (!app.isPackaged) {
    mainWindow.webContents.on('before-input-event', (_event, input) => {
      if (input.type === 'keyDown' && input.key === 'F12') {
        mainWindow?.webContents.toggleDevTools()
      }
    })
  }

  if (process.env.ELECTRON_RENDERER_URL) {
    void mainWindow.loadURL(process.env.ELECTRON_RENDERER_URL)
  } else {
    void mainWindow.loadFile(path.join(__dirname, '../renderer/index.html'))
  }
}

app.on('window-all-closed', () => {
  app.quit()
})

app.on('before-quit', () => {
  connections?.shutdown()
})
