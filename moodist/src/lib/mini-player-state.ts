import type { SoundStore } from '@/stores/sound';
import { selectedSoundIdsInOrder } from '@/lib/sound-catalog';

export interface MiniPlayerStatePayload {
  isPlaying: boolean;
  noSelected: boolean;
  hasHistory: boolean;
  selectedIds: Array<string>;
}

export function buildMiniPlayerState(state: SoundStore): MiniPlayerStatePayload {
  return {
    isPlaying: state.isPlaying,
    noSelected: state.noSelected(),
    hasHistory: !!state.history,
    selectedIds: selectedSoundIdsInOrder(state.sounds),
  };
}

export function serializeMiniPlayerState(s: MiniPlayerStatePayload): string {
  return JSON.stringify([
    s.isPlaying,
    s.noSelected,
    s.hasHistory,
    s.selectedIds.join(','),
  ]);
}
