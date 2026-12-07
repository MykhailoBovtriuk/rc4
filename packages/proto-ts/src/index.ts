import { ACTIONS, PROTOCOL_VERSION } from './generated.ts';

export type * from './generated.ts';
export { ACTIONS, PROTOCOL_VERSION };

export type ActionName = (typeof ACTIONS)[number];

/** `id` is `null` only for `pointer.*`, which the agent never acknowledges. */
export function encodeCmd(id: number | null, action: ActionName, args?: object): string {
  const msg: Record<string, unknown> = { v: PROTOCOL_VERSION, type: 'cmd' };
  if (id !== null) msg.id = id;
  msg.action = action;
  if (args !== undefined) msg.args = args;
  return JSON.stringify(msg);
}
