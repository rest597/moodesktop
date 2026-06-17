import { sounds } from '@/data/sounds';

import type { Sound } from '@/data/types';

const flat: Array<Sound> = sounds.categories.flatMap(c => c.sounds);

const byId = new Map<string, Sound>(flat.map(s => [s.id, s]));

export function getSoundById(id: string): Sound | undefined {
  return byId.get(id);
}

/** Category order, then declaration order within each category. */
export function selectedSoundIdsInOrder(
  selected: Record<string, { isSelected?: boolean }>,
): Array<string> {
  const out: Array<string> = [];
  for (const c of sounds.categories) {
    for (const s of c.sounds) {
      if (selected[s.id]?.isSelected) {
        out.push(s.id);
      }
    }
  }
  return out;
}
