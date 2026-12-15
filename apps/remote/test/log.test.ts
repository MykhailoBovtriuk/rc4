import { describe, expect, it } from 'vitest';
import { EventLog } from '../src/lib/log.ts';

describe('EventLog', () => {
  it('keeps the newest entries up to the limit', () => {
    const log = new EventLog(3, () => 0);
    for (const n of [1, 2, 3, 4]) log.add('info', `e${n}`);
    expect(log.entries.map((e) => e.message)).toEqual(['e2', 'e3', 'e4']);
  });

  it('notifies subscribers and stops after unsubscribe', () => {
    const log = new EventLog(10, () => 0);
    const seen: string[] = [];
    const off = log.subscribe(() => seen.push(log.entries.at(-1)!.message));
    log.add('info', 'a');
    off();
    log.add('info', 'b');
    expect(seen).toEqual(['a']);
  });

  it('exports CSV with a header and quoted fields', () => {
    const log = new EventLog(10, () => Date.UTC(2026, 11, 8, 9, 30, 0, 5));
    log.add('error', 'ws close code=1006, reason="x"');
    expect(log.toCsv()).toBe('time,level,message\r\n2026-12-08T09:30:00.005Z,error,"ws close code=1006, reason=""x"""\r\n');
  });
});
