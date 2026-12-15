import type { LogLevel } from '../log.ts';
import type { PairingOffer } from '../pairing/parseHash.ts';
import type { Identity, IdentityStore } from '../storage/identity.ts';
import type { ActionName, Outgoing } from '@rc4/proto-ts';

export type ConnState =
  | 'connecting'
  | 'handshaking'
  | 'awaitingApproval'
  | 'connected'
  | 'offline'
  | 'needsPairing'
  | 'wrongComputer'
  | 'rejected';

export interface WebSocketLike {
  binaryType: string;
  onopen: (() => void) | null;
  onmessage: ((ev: { data: unknown }) => void) | null;
  onclose: ((ev: { code: number }) => void) | null;
  onerror: (() => void) | null;
  send(data: Uint8Array): void;
  close(code?: number, reason?: string): void;
}

export interface ConnectionOptions {
  url: string;
  socketFactory?: (url: string) => WebSocketLike;
  identity: Identity | null;
  pairing: PairingOffer | null;
  deviceName: string;
  store?: IdentityStore;
  log?: (level: LogLevel, message: string) => void;
}

export interface Connection {
  readonly state: ConnState;
  readonly code: string | null;
  readonly error: string | null;
  readonly agentName: string | null;
  onState(cb: (s: ConnState) => void): () => void;
  onMessage(cb: (m: Outgoing) => void): () => void;
  send(action: ActionName, args?: object): boolean;
  /** Call when the page becomes visible: reconnects at once instead of waiting for backoff. */
  wake(): void;
  /** Drops a socket that has not opened yet (or a pending retry) and opens a new one now. */
  reconnect(): void;
  /** Sends the code the person read on the computer; false (and nothing sent) when it is not this handshake's code. */
  confirmCode(typed: string): boolean;
  /** Tells the agent to drop this phone, deletes the saved key and waits for a new QR scan. */
  forget(): void;
  close(): void;
}

export const MODE_XX = 0x01;
export const MODE_IK = 0x02;
export const PING_INTERVAL_MS = 10_000;
export const IDLE_TIMEOUT_MS = 25_000;
/** Safari on iOS 18 has been seen to hold a WebSocket about 30 s before its TCP connect. */
export const CONNECT_TIMEOUT_MS = 45_000;
const BACKOFF_MS = [500, 1000, 2000, 5000];

export const TEXT_EXPIRED = 'The code has expired, scan a new QR';
export const TEXT_DECLINED = 'The computer declined the connection';
export const TEXT_TIMEOUT = 'Nobody confirmed the connection on the computer in time';

export function backoffDelay(attempt: number): number {
  return BACKOFF_MS[Math.min(attempt, BACKOFF_MS.length - 1)]!;
}
