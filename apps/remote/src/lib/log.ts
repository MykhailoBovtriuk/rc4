export type LogLevel = 'info' | 'warn' | 'error';

export interface LogEntry {
  time: number;
  level: LogLevel;
  message: string;
}

const csvField = (s: string) => (/[",\r\n]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s);

export class EventLog {
  entries: LogEntry[] = [];
  private listeners = new Set<() => void>();

  constructor(
    private readonly limit = 500,
    private readonly now: () => number = Date.now,
  ) {}

  add(level: LogLevel, message: string) {
    this.entries = [...this.entries.slice(-(this.limit - 1)), { time: this.now(), level, message }];
    for (const cb of this.listeners) cb();
  }

  subscribe(cb: () => void): () => void {
    this.listeners.add(cb);
    return () => this.listeners.delete(cb);
  }

  toCsv(): string {
    const rows = this.entries.map((e) =>
      [new Date(e.time).toISOString(), e.level, e.message].map(csvField).join(','),
    );
    return ['time,level,message', ...rows].map((r) => `${r}\r\n`).join('');
  }
}

export const eventLog = new EventLog();
