import type { AvelogApi } from '@shared/types'

declare global {
  interface Window {
    avelog: AvelogApi
  }
}

export {}
