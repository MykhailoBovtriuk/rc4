export interface Box {
  name: string;
  left: number;
  right: number;
}

export interface View {
  innerWidth: number;
  clientWidth: number;
  scrollWidth: number;
  visualWidth: number;
  scale: number;
}

const round = (n: number) => Math.round(n * 10) / 10;

/** One log line on whether the page is wider than the screen, and which boxes stick out. */
export function layoutReport(view: View, boxes: Box[]): string {
  const edge = view.clientWidth + 1;
  const out = boxes.filter((b) => b.right > edge || b.left < -1).toSorted((a, b) => b.right - a.right);
  const sizes =
    `inner ${round(view.innerWidth)}, client ${round(view.clientWidth)}, scroll ${round(view.scrollWidth)}, ` +
    `visual ${round(view.visualWidth)} at ${round(view.scale)}x`;
  const wide = out.length > 0 || view.scrollWidth > edge || view.scale !== 1;
  if (!wide) return `layout fits: ${sizes}`;
  const names = out.slice(0, 4).map((b) => `${b.name} ${round(b.left)}..${round(b.right)}`);
  return `layout too wide: ${sizes}${names.length > 0 ? `; past the edge: ${names.join(', ')}` : ''}`;
}

const nameOf = (el: Element) =>
  `${el.tagName.toLowerCase()}${el.classList.length > 0 ? `.${[...el.classList].join('.')}` : ''}`;

/** Measures the live page; the remote logs it so a phone that scrolls sideways can say why. */
export function measureLayout(): string {
  const doc = document.documentElement;
  const boxes = [...document.querySelectorAll('body *')].map((el) => {
    const r = el.getBoundingClientRect();
    return { name: nameOf(el), left: r.left, right: r.right };
  });
  const vv = window.visualViewport;
  return layoutReport(
    {
      innerWidth: window.innerWidth,
      clientWidth: doc.clientWidth,
      scrollWidth: doc.scrollWidth,
      visualWidth: vv?.width ?? window.innerWidth,
      scale: vv?.scale ?? 1,
    },
    boxes,
  );
}
