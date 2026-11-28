const IAC = 255
const DONT = 254
const DO = 253
const WONT = 252
const WILL = 251
const SB = 250
const SE = 240

const OPT_BINARY = 0
const OPT_ECHO = 1
const OPT_SGA = 3
const OPT_TTYPE = 24
const OPT_NAWS = 31

type State = 'data' | 'iac' | 'negotiation' | 'sub' | 'sub-iac'

/**
 * Cliente Telnet mínimo com negociação IAC/NAWS/TTYPE.
 * Devolve somente os bytes que devem ser exibidos no terminal.
 */
export class TelnetParser {
  private state: State = 'data'
  private negotiationCommand = 0
  private subOption = 0
  private subData: number[] = []
  private output: Buffer[] = []
  private pendingCR = false

  constructor(
    private readonly send: (data: Buffer) => void,
    private readonly getSize: () => { cols: number; rows: number }
  ) {}

  start(): void {
    this.send(Buffer.from([IAC, WILL, OPT_TTYPE, IAC, WILL, OPT_NAWS, IAC, WILL, OPT_SGA]))
  }

  resize(): void {
    const { cols, rows } = this.getSize()
    this.send(
      Buffer.from([
        IAC,
        SB,
        OPT_NAWS,
        (cols >> 8) & 0xff,
        cols & 0xff,
        (rows >> 8) & 0xff,
        rows & 0xff,
        IAC,
        SE
      ])
    )
  }

  push(chunk: Buffer): Buffer {
    this.output = []
    for (const byte of chunk) this.consume(byte)
    return Buffer.concat(this.output)
  }

  /**
   * Codifica dados do terminal para a rede Telnet:
   * - escapa IAC (255) como IAC IAC;
   * - converte CR isolado em CRLF (Enter do xterm envia apenas CR).
   */
  encode(data: string): Buffer {
    const input = Buffer.from(data, 'utf8')
    const output: number[] = []

    for (let index = 0; index < input.length; index += 1) {
      const byte = input[index]

      if (byte === IAC) {
        output.push(IAC, IAC)
        continue
      }

      if (byte === 13) {
        const next = input[index + 1]
        if (next === 10) {
          output.push(13)
        } else if (next === 0) {
          output.push(13, 10)
          index += 1
        } else {
          output.push(13, 10)
        }
        continue
      }

      output.push(byte)
    }

    return Buffer.from(output)
  }

  private emit(byte: number): void {
    if (this.pendingCR) {
      this.pendingCR = false
      if (byte === 0) {
        this.output.push(Buffer.from([13, 10]))
        return
      }
    }
    if (byte === 13) {
      this.pendingCR = true
    }
    this.output.push(Buffer.from([byte]))
  }

  private consume(byte: number): void {
    switch (this.state) {
      case 'data':
        if (byte === IAC) this.state = 'iac'
        else this.emit(byte)
        return

      case 'iac':
        if (byte === IAC) {
          this.emit(IAC)
          this.state = 'data'
        } else if (byte === DO || byte === DONT || byte === WILL || byte === WONT) {
          this.negotiationCommand = byte
          this.state = 'negotiation'
        } else if (byte === SB) {
          this.subOption = -1
          this.subData = []
          this.state = 'sub'
        } else {
          // NOP, GA, AYT, etc.
          this.state = 'data'
        }
        return

      case 'negotiation': {
        const option = byte
        if (this.negotiationCommand === DO) {
          if (option === OPT_TTYPE || option === OPT_NAWS || option === OPT_SGA) {
            this.send(Buffer.from([IAC, WILL, option]))
            if (option === OPT_NAWS) this.resize()
          } else {
            this.send(Buffer.from([IAC, WONT, option]))
          }
        } else if (this.negotiationCommand === DONT) {
          this.send(Buffer.from([IAC, WONT, option]))
        } else if (this.negotiationCommand === WILL) {
          if (option === OPT_ECHO || option === OPT_SGA || option === OPT_BINARY) {
            this.send(Buffer.from([IAC, DO, option]))
          } else {
            this.send(Buffer.from([IAC, DONT, option]))
          }
        } else if (this.negotiationCommand === WONT) {
          this.send(Buffer.from([IAC, DONT, option]))
        }
        this.state = 'data'
        return
      }

      case 'sub':
        if (this.subOption === -1) {
          this.subOption = byte
          return
        }
        if (byte === IAC) {
          this.state = 'sub-iac'
        } else {
          this.subData.push(byte)
        }
        return

      case 'sub-iac':
        if (byte === SE) {
          this.finishSubnegotiation()
          this.state = 'data'
        } else if (byte === IAC) {
          this.subData.push(IAC)
          this.state = 'sub'
        } else {
          this.state = 'sub'
        }
        return
    }
  }

  private finishSubnegotiation(): void {
    if (this.subOption === OPT_TTYPE && this.subData[0] === 1) {
      // SEND -> responde o tipo de terminal
      const value = Buffer.from('XTERM-256COLOR', 'ascii')
      this.send(Buffer.from([IAC, SB, OPT_TTYPE, 0, ...value, IAC, SE]))
    }
  }
}
