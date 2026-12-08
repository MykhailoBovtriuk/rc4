import { del, get, set } from 'idb-keyval';

/** Every key is base64url. IndexedDB is per origin, so each computer's address keeps its own. */
export interface Identity {
  privateKey: string;
  publicKey: string;
  agentPublicKey: string;
  agentFingerprint: string;
  agentName: string;
}

export interface IdentityStore {
  save(identity: Identity): Promise<void>;
  clear(): Promise<void>;
}

const KEY = 'rc4.identity.v1';

function isIdentity(v: unknown): v is Identity {
  if (typeof v !== 'object' || v === null) return false;
  const o = v as Record<string, unknown>;
  return ['privateKey', 'publicKey', 'agentPublicKey', 'agentFingerprint', 'agentName'].every(
    (k) => typeof o[k] === 'string',
  );
}

export async function loadIdentity(): Promise<Identity | null> {
  const v: unknown = await get(KEY);
  return isIdentity(v) ? v : null;
}

export function saveIdentity(identity: Identity): Promise<void> {
  return set(KEY, identity);
}

export function clearIdentity(): Promise<void> {
  return del(KEY);
}

export const idbIdentityStore: IdentityStore = { save: saveIdentity, clear: clearIdentity };
