export function throttle<A extends unknown[]>(fn: (...a: A) => void, ms: number): (...a: A) => void {
  let timer: ReturnType<typeof setTimeout> | null = null;
  let pending: A | null = null;
  const release = () => {
    if (pending) {
      const args = pending;
      pending = null;
      fn(...args);
      timer = setTimeout(release, ms);
    } else {
      timer = null;
    }
  };
  return (...a: A) => {
    if (timer) {
      pending = a;
      return;
    }
    fn(...a);
    timer = setTimeout(release, ms);
  };
}
