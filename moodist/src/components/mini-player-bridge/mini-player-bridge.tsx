import { useEffect, useRef } from 'react';

import {
  MINI_PLAYER_ACTION,
  MINI_PLAYER_REQUEST_SYNC,
  MINI_PLAYER_STATE,
} from '@/constants/mini-player';
import { isTauriRuntime } from '@/lib/tauri-env';
import {
  buildMiniPlayerState,
  serializeMiniPlayerState,
} from '@/lib/mini-player-state';
import { useSoundStore } from '@/stores/sound';
import { useSnackbar } from '@/contexts/snackbar';

function readActionPayload(raw: unknown): { action: string; soundId?: string } {
  if (!raw || typeof raw !== 'object') {
    return { action: '' };
  }
  const o = raw as Record<string, unknown>;
  const action = typeof o.action === 'string' ? o.action : '';
  let soundId: string | undefined;
  if (typeof o.soundId === 'string') {
    soundId = o.soundId;
  } else if (typeof o.sound_id === 'string') {
    soundId = o.sound_id;
  }
  return { action, soundId };
}

function pushMiniState(): void {
  if (!isTauriRuntime()) return;

  void import('@tauri-apps/api/event').then(({ emitTo }) => {
    const payload = buildMiniPlayerState(useSoundStore.getState());
    emitTo('mini', MINI_PLAYER_STATE, payload).catch(() => {});
  });
}

export function MiniPlayerBridge() {
  const showSnackbar = useSnackbar();
  const lastSerialized = useRef<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    const flush = () => {
      const payload = buildMiniPlayerState(useSoundStore.getState());
      const key = serializeMiniPlayerState(payload);
      if (lastSerialized.current === key) return;
      lastSerialized.current = key;
      pushMiniState();
    };

    const unsubHydration = useSoundStore.persist.onFinishHydration(() => {
      flush();
    });

    if (useSoundStore.persist.hasHydrated()) {
      flush();
    }

    let unlistenSync: (() => void) | undefined;
    let unlistenAction: (() => void) | undefined;

    void import('@tauri-apps/api/event').then(({ listen }) => {
      listen(MINI_PLAYER_REQUEST_SYNC, () => {
        lastSerialized.current = null;
        flush();
      }).then(fn => {
        unlistenSync = fn;
      });

      listen(MINI_PLAYER_ACTION, event => {
        const { action, soundId } = readActionPayload(event.payload);
        const store = useSoundStore.getState();

        if (action === 'togglePlay') {
          if (store.locked) return;
          if (store.noSelected()) {
            showSnackbar('Please first select a sound to play.');
            return;
          }
          store.togglePlay();
        } else if (action === 'restoreOrClear') {
          if (store.locked) return;
          if (store.history) {
            store.restoreHistory();
          } else if (!store.noSelected()) {
            store.unselectAll(true);
          }
        } else if (action === 'unselect' && soundId != null && soundId !== '') {
          if (store.locked) return;
          store.unselect(soundId);
          store.setVolume(soundId, 0.5);
        }
      }).then(fn => {
        unlistenAction = fn;
      });
    });

    const unsubStore = useSoundStore.subscribe(state => {
      const payload = buildMiniPlayerState(state);
      const key = serializeMiniPlayerState(payload);
      if (lastSerialized.current === key) return;
      lastSerialized.current = key;
      pushMiniState();
    });

    return () => {
      unsubHydration();
      unsubStore();
      unlistenSync?.();
      unlistenAction?.();
    };
  }, [showSnackbar]);

  return null;
}
