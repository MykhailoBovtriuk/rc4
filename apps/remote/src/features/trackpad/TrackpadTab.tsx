import type { Ctx } from '../../shared/ui/common.tsx';
import { PadButtons } from './PadButtons.tsx';
import { PadScroll } from './PadScroll.tsx';
import { PadSurface } from './PadSurface.tsx';

export function TrackpadTab({ ctx }: { ctx: Ctx }) {
  return (
    <div class="main fill">
      <div class="pad">
        <div class="pad-area">
          <PadSurface ctx={ctx} />
          <PadScroll ctx={ctx} />
        </div>
        {ctx.can('pointer.click') && <PadButtons send={ctx.send} />}
      </div>
    </div>
  );
}
