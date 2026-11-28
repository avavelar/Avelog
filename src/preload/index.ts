import { contextBridge, ipcRenderer } from 'electron'
import { IPC } from '@shared/ipc'
import type {
  AvelogApi,
  ConnectionDataEvent,
  ConnectionExitEvent,
  ConnectionStatusEvent,
  HostKeyRequest,
  LogStateEvent,
  TerminalAction
} from '@shared/types'

function on<T>(channel: string, callback: (payload: T) => void): () => void {
  const listener = (_event: Electron.IpcRendererEvent, payload: T): void => callback(payload)
  ipcRenderer.on(channel, listener)
  return () => ipcRenderer.removeListener(channel, listener)
}

const api: AvelogApi = {
  app: {
    info: () => ipcRenderer.invoke(IPC.appInfo),
    openExternal: (url) => ipcRenderer.invoke(IPC.appOpenExternal, url),
    showDataFolder: () => ipcRenderer.invoke(IPC.appShowDataFolder)
  },
  state: {
    get: () => ipcRenderer.invoke(IPC.stateGet),
    saveSettings: (settings) => ipcRenderer.invoke(IPC.settingsSave, settings)
  },
  hosts: {
    save: (input) => ipcRenderer.invoke(IPC.hostsSave, input),
    remove: (id) => ipcRenderer.invoke(IPC.hostsRemove, id),
    duplicate: (id) => ipcRenderer.invoke(IPC.hostsDuplicate, id),
    touch: (id) => ipcRenderer.invoke(IPC.hostsTouch, id)
  },
  groups: {
    save: (input) => ipcRenderer.invoke(IPC.groupsSave, input),
    remove: (id) => ipcRenderer.invoke(IPC.groupsRemove, id)
  },
  keys: {
    save: (input) => ipcRenderer.invoke(IPC.keysSave, input),
    remove: (id) => ipcRenderer.invoke(IPC.keysRemove, id),
    readFile: () => ipcRenderer.invoke(IPC.keysReadFile)
  },
  snippets: {
    save: (input) => ipcRenderer.invoke(IPC.snippetsSave, input),
    remove: (id) => ipcRenderer.invoke(IPC.snippetsRemove, id)
  },
  connections: {
    connect: (request) => ipcRenderer.invoke(IPC.connect, request),
    write: (id, data) => ipcRenderer.send(IPC.write, id, data),
    resize: (id, cols, rows) => ipcRenderer.send(IPC.resize, id, cols, rows),
    disconnect: (id) => ipcRenderer.send(IPC.disconnect, id),
    respondHostKey: (requestId, accept) => ipcRenderer.send(IPC.hostKeyResponse, requestId, accept)
  },
  logging: {
    start: (connectionId) => ipcRenderer.invoke(IPC.logStart, connectionId),
    stop: (connectionId) => ipcRenderer.invoke(IPC.logStop, connectionId),
    reveal: (filePath) => ipcRenderer.send(IPC.logReveal, filePath),
    chooseDirectory: () => ipcRenderer.invoke(IPC.logChooseDir)
  },
  ui: {
    showTerminalMenu: (hasSelection) => ipcRenderer.send(IPC.terminalMenu, hasSelection),
    setTitleBar: (colors) => ipcRenderer.send(IPC.titleBar, colors)
  },
  clipboard: {
    write: (text) => ipcRenderer.send(IPC.clipboardWrite, text),
    read: () => ipcRenderer.invoke(IPC.clipboardRead)
  },
  events: {
    onData: (callback) => on<ConnectionDataEvent>(IPC.evtData, callback),
    onStatus: (callback) => on<ConnectionStatusEvent>(IPC.evtStatus, callback),
    onExit: (callback) => on<ConnectionExitEvent>(IPC.evtExit, callback),
    onHostKey: (callback) => on<HostKeyRequest>(IPC.evtHostKey, callback),
    onLogState: (callback) => on<LogStateEvent>(IPC.evtLogState, callback),
    onTerminalAction: (callback) => on<TerminalAction>(IPC.evtTerminalAction, callback)
  }
}

contextBridge.exposeInMainWorld('avelog', api)
