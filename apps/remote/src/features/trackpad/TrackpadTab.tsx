import type { Ctx } from '../../shared/ui/common.tsx';
import { PadButtons } from './PadButtons.tsx';
import { PadSurface } from './PadSurface.tsx';

export function TrackpadTab({ ctx }: { ctx: Ctx }) {
  return (
    <div class="main fill">
      <div class="pad">
        <PadSurface ctx={ctx} />
        {ctx.can('pointer.click') && <PadButtons send={ctx.send} />}
      </div>
    </div>
  );
}
