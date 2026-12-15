import type { ComponentChildren } from 'preact';

function Svg({ size = 24, children }: { size?: number; children: ComponentChildren }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

type P = { size?: number };
const path = (...d: string[]) => d.map((x) => <path key={x} d={x} />);
const speaker = 'M11 5 6 9H2v6h4l5 4V5Z';

export const Monitor = (p: P) => <Svg {...p}><rect x="3" y="4" width="18" height="12" rx="2" />{path('M8 20h8M12 16v4')}</Svg>;
export const ScreenOff = (p: P) => <Svg {...p}><rect x="3" y="4" width="18" height="12" rx="2" />{path('M8 20h8M12 16v4', 'M2 2l20 20')}</Svg>;
export const Note = (p: P) => <Svg {...p}>{path('M9 18V5l12-2v13')}<circle cx="6" cy="18" r="3" /><circle cx="18" cy="16" r="3" /></Svg>;
export const Prev = (p: P) => <Svg {...p}>{path('M19 20 9 12l10-8v16Z', 'M5 19V5')}</Svg>;
export const Next = (p: P) => <Svg {...p}>{path('m5 4 10 8-10 8V4Z', 'M19 5v14')}</Svg>;
export const Pause = ({ size = 40 }: P) => (
  <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <rect x="6" y="4" width="4" height="16" rx="1" />
    <rect x="14" y="4" width="4" height="16" rx="1" />
  </svg>
);
export const Play = ({ size = 40 }: P) => (
  <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M7 4v16l13-8L7 4Z" />
  </svg>
);
export const VolDown = (p: P) => <Svg {...p}>{path(speaker, 'M16 12h6')}</Svg>;
export const VolUp = (p: P) => <Svg {...p}>{path(speaker, 'M19 9v6M16 12h6')}</Svg>;
export const Mute = (p: P) => <Svg {...p}>{path(speaker, 'm22 9-6 6M16 9l6 6')}</Svg>;
export const Grid = (p: P) => (
  <Svg {...p}>
    <rect x="3" y="3" width="7" height="7" rx="1.5" />
    <rect x="14" y="3" width="7" height="7" rx="1.5" />
    <rect x="3" y="14" width="7" height="7" rx="1.5" />
    <rect x="14" y="14" width="7" height="7" rx="1.5" />
  </Svg>
);
export const Trackpad = (p: P) => <Svg {...p}><rect x="3" y="4" width="18" height="16" rx="3" />{path('M3 15h18M12 15v5')}</Svg>;
export const Desktops = (p: P) => (
  <Svg {...p}>
    <rect x="2" y="7" width="14" height="10" rx="1.5" />
    {path('M8 7V5.5A1.5 1.5 0 0 1 9.5 4h11A1.5 1.5 0 0 1 22 5.5v8a1.5 1.5 0 0 1-1.5 1.5H16')}
  </Svg>
);
export const Power = (p: P) => <Svg {...p}>{path('M12 3v9', 'M6.4 6.6a8 8 0 1 0 11.2 0')}</Svg>;
export const Fullscreen = (p: P) => <Svg {...p}>{path('M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3')}</Svg>;
export const Minimize = (p: P) => <Svg {...p}>{path('M5 12h14')}</Svg>;
export const NewWindow = (p: P) => <Svg {...p}><rect x="3" y="5" width="18" height="14" rx="2" />{path('M12 9v6M9 12h6')}</Svg>;
export const Close = (p: P) => <Svg {...p}>{path('M18 6 6 18M6 6l12 12')}</Svg>;
export const Undo = (p: P) => <Svg {...p}>{path('M9 14 4 9l5-5', 'M4 9h11a5 5 0 0 1 0 10h-3')}</Svg>;
export const Redo = (p: P) => <Svg {...p}>{path('m15 14 5-5-5-5', 'M20 9H9a5 5 0 0 0 0 10h3')}</Svg>;
export const Search = (p: P) => <Svg {...p}><circle cx="11" cy="11" r="7" />{path('m21 21-4.3-4.3')}</Svg>;
export const Save = (p: P) => <Svg {...p}>{path('M5 3h11l3 3v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z', 'M7 3v5h8M7 21v-7h10v7')}</Svg>;
export const ChevronLeft = (p: P) => <Svg {...p}>{path('m15 18-6-6 6-6')}</Svg>;
export const ChevronRight = (p: P) => <Svg {...p}>{path('m9 18 6-6-6-6')}</Svg>;
export const Plus = (p: P) => <Svg {...p}>{path('M12 5v14M5 12h14')}</Svg>;
export const Sun = (p: P) => <Svg {...p}><circle cx="12" cy="12" r="4" />{path('M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4')}</Svg>;
export const Moon = (p: P) => <Svg {...p}>{path('M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z')}</Svg>;
export const Lock = (p: P) => <Svg {...p}><rect x="5" y="11" width="14" height="10" rx="2" />{path('M8 11V7a4 4 0 0 1 8 0v4')}</Svg>;
export const Leave = (p: P) => <Svg {...p}>{path('M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4', 'm16 17 5-5-5-5', 'M21 12H9')}</Svg>;
export const Overview = (p: P) => (
  <Svg {...p}>
    <rect x="2" y="6" width="5" height="12" rx="1" />
    <rect x="9.5" y="4" width="5" height="16" rx="1" />
    <rect x="17" y="6" width="5" height="12" rx="1" />
  </Svg>
);
export const ShowDesktop = (p: P) => <Svg {...p}><rect x="3" y="4" width="18" height="14" rx="2" />{path('M8 21h8')}</Svg>;
export const Check = (p: P) => <Svg {...p}>{path('M20 6 9 17l-5-5')}</Svg>;
export const Pointer = (p: P) => <Svg {...p}>{path('M4 4l7 17 2.5-7.5L21 11 4 4Z')}</Svg>;
