import fs from 'node:fs'

export interface LogMeta {
  label: string
  address: string
  port: number
  protocol: 'ssh' | 'telnet'
}

type FilterState = 'text' | 'esc' | 'charset' | 'csi' | 'osc' | 'osc-esc' | 'string' | 'string-esc'

/**
 * Remove sequências de controle do terminal (cores, títulos, hyperlinks)
 * para que o arquivo .txt fique legível no Bloco de Notas.
 */
class TextFilter {
  private state: FilterState = 'text'
  private pendingCR = false
  private output: number[] = []

  push(input: Buffer): Buffer {
    this.output = []
    for (const byte of input) this.consume(byte)
    return Buffer.from(this.output)
  }

  private textByte(byte: number): void {
    if (this.pendingCR) {
      this.pendingCR = false
      if (byte === 10) {
        this.output.push(13, 10)
        return
      }
      this.output.push(13, 10)
    }

    if (byte === 13) {
      this.pendingCR = true
      return
    }
    if (byte === 10) {
      this.output.push(13, 10)
      return
    }
    if (byte === 9) {
      this.output.push(9)
      return
    }
    if (byte < 32 || byte === 127) return
    this.output.push(byte)
  }

  private consume(byte: number): void {
    switch (this.state) {
      case 'text':
        if (byte === 0x1b) this.state = 'esc'
        else this.textByte(byte)
        return

      case 'esc':
        if (byte === 0x5b) this.state = 'csi'
        else if (byte === 0x5d) this.state = 'osc'
        else if (byte === 0x50 || byte === 0x58 || byte === 0x5e || byte === 0x5f) this.state = 'string'
        else if (byte >= 0x20 && byte <= 0x2f) this.state = 'charset'
        else if (byte !== 0x1b) this.state = 'text'
        return

      case 'charset':
        if (byte >= 0x30 && byte <= 0x7e) this.state = 'text'
        else if (byte === 0x1b) this.state = 'esc'
        return

      case 'csi':
        if (byte >= 0x40 && byte <= 0x7e) this.state = 'text'
        else if (byte === 0x1b) this.state = 'esc'
        return

      case 'osc':
        if (byte === 0x07) this.state = 'text'
        else if (byte === 0x1b) this.state = 'osc-esc'
        return

      case 'osc-esc':
        if (byte === 0x5c) this.state = 'text'
        else if (byte !== 0x1b) this.state = 'osc'
        return

      case 'string':
        if (byte === 0x1b) this.state = 'string-esc'
        return

      case 'string-esc':
        if (byte === 0x5c) this.state = 'text'
        else if (byte !== 0x1b) this.state = 'string'
        return
    }
  }
}

function formatDate(date: Date): string {
  return new Intl.DateTimeFormat('pt-BR', {
    dateStyle: 'short',
    timeStyle: 'medium'
  }).format(date)
}

function formatDuration(ms: number): string {
  const total = Math.max(0, Math.round(ms / 1000))
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor((total % 3600) / 60)
  const seconds = total % 60
  return [hours, minutes, seconds].map((value) => String(value).padStart(2, '0')).join(':')
}

export class SessionLogger {
  readonly startedAt = new Date()
  bytes = 0
  private stream: fs.WriteStream
  private stopped = false
  private writeError: string | null = null
  private filter = new TextFilter()

  constructor(
    readonly filePath: string,
    private readonly meta: LogMeta,
    private readonly onError: (message: string) => void
  ) {
    this.stream = fs.createWriteStream(filePath, { flags: 'w' })
    this.stream.on('error', (error) => {
      this.writeError = error.message
      this.onError(`Falha ao gravar o log: ${error.message}`)
    })

    const header = [
      '================================================================',
      ' Avelog - Registro de sessão',
      ` Host: ${meta.label} (${meta.address}:${meta.port})`,
      ` Protocolo: ${meta.protocol.toUpperCase()}`,
      ` Início: ${formatDate(this.startedAt)}`,
      '================================================================',
      '',
      ''
    ].join('\r\n')
    this.writeRaw(header)
  }

  private writeRaw(data: string | Buffer): void {
    if (this.stopped) return
    const buffer = typeof data === 'string' ? Buffer.from(data, 'utf8') : data
    this.bytes += buffer.length
    this.stream.write(buffer)
  }

  write(data: Buffer | string): void {
    if (this.stopped || this.writeError) return
    const input = typeof data === 'string' ? Buffer.from(data, 'utf8') : data
    const filtered = this.filter.push(input)
    if (filtered.length) this.writeRaw(filtered)
  }

  stop(reason: 'stopped' | 'closed' | 'error' = 'stopped'): { path: string; bytes: number; startedAt: number } {
    if (!this.stopped) {
      this.stopped = true
      const end = new Date()
      const footer = [
        '',
        '',
        '================================================================',
        ` Sessão encerrada: ${formatDate(end)}`,
        ` Duração: ${formatDuration(end.getTime() - this.startedAt.getTime())}`,
        ` Tamanho do registro: ${(this.bytes / 1024).toFixed(1)} KB`,
        ` Motivo: ${reason === 'closed' ? 'conexão encerrada' : reason === 'error' ? 'erro na gravação' : 'gravação interrompida pelo usuário'}`,
        '================================================================',
        ''
      ].join('\r\n')
      this.stream.end(footer)
    }
    return {
      path: this.filePath,
      bytes: this.bytes,
      startedAt: this.startedAt.getTime()
    }
  }
}
