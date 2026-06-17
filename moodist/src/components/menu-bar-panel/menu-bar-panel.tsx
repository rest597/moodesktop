import { useCallback, useEffect, useState } from 'react';
import { BiPause, BiPlay, BiTrash, BiUndo } from 'react-icons/bi/index';

import {
  MINI_PLAYER_FOCUSED,
  MINI_PLAYER_STATE,
} from '@/constants/mini-player';
import { isTauriRuntime } from '@/lib/tauri-env';
import type { MiniPlayerStatePayload } from '@/lib/mini-player-state';
import { getSoundById } from '@/lib/sound-catalog';

import styles from './menu-bar-panel.module.css';

const defaultState: MiniPlayerStatePayload = {
  isPlaying: false,
  noSelected: true,
  hasHistory: false,
  selectedIds: [],
};

export function MenuBarPanel() {
  const [state, setState] = useState<MiniPlayerStatePayload>(defaultState);

  const invokeCmd = useCallback((cmd: string, args?: Record<string, unknown>) => {
    if (!isTauriRuntime()) return;
    void import('@tauri-apps/api/core').then(({ invoke }) => {
      invoke(cmd, args ?? {}).catch(err => {
        console.error(`[menu-bar] ${cmd}`, err);
      });
    });
  }, []);

  const requestSync = useCallback(() => {
    invokeCmd('mini_player_request_sync');
  }, [invokeCmd]);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    requestSync();

    let unlistenState: (() => void) | undefined;
    let unlistenFocus: (() => void) | undefined;

    void import('@tauri-apps/api/event').then(({ listen }) => {
      listen<MiniPlayerStatePayload>(MINI_PLAYER_STATE, e => {
        setState(e.payload);
      }).then(fn => {
        unlistenState = fn;
      });

      listen(MINI_PLAYER_FOCUSED, () => {
        requestSync();
      }).then(fn => {
        unlistenFocus = fn;
      });
    });

    return () => {
      unlistenState?.();
      unlistenFocus?.();
    };
  }, [requestSync]);

  const onTogglePlay = () => {
    invokeCmd('mini_player_toggle_play');
  };

  const onRestoreOrClear = () => {
    invokeCmd('mini_player_restore_or_clear');
  };

  const onRemoveSound = (id: string) => {
    invokeCmd('mini_player_unselect', { sound_id: id });
  };

  const revertDisabled =
    state.noSelected && !state.hasHistory;
  const playDisabled = state.noSelected;

  return (
    <div className={styles.root}>
      <div className={styles.row}>
        <button
          aria-label={state.isPlaying ? 'Pause' : 'Play'}
          className={styles.iconBtn}
          disabled={playDisabled}
          type="button"
          onClick={onTogglePlay}
        >
          {state.isPlaying ? <BiPause /> : <BiPlay />}
        </button>
        <button
          aria-label={
            state.hasHistory ? 'Restore previous selection' : 'Clear selection'
          }
          className={styles.iconBtn}
          disabled={revertDisabled}
          type="button"
          onClick={onRestoreOrClear}
        >
          {state.hasHistory ? <BiUndo /> : <BiTrash />}
        </button>
      </div>
      <div className={styles.scrollRow}>
        {state.selectedIds.length === 0 ? (
          <span className={styles.empty}>No sounds selected</span>
        ) : (
          <div className={styles.chips}>
            {state.selectedIds.map(id => {
              const meta = getSoundById(id);
              return (
                <button
                  key={id}
                  aria-label={`Remove ${meta?.label ?? id}`}
                  className={styles.chip}
                  type="button"
                  onKeyDown={e => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault();
                      onRemoveSound(id);
                    }
                  }}
                  onPointerDown={e => {
                    if (e.button !== 0) return;
                    e.preventDefault();
                    onRemoveSound(id);
                  }}
                >
                  <span className={styles.chipIcon}>{meta?.icon}</span>
                  <span className={styles.chipOverlay}>
                    <BiTrash aria-hidden className={styles.chipTrash} />
                  </span>
                </button>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
