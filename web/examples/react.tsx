// React wrapper — lifecycle-safe: create on mount, dispose on unmount.
import { useEffect, useRef } from "react";
import { createPlayer } from "@rustmotion/web/player";
import type { Player } from "@rustmotion/web/player";

export function RustMotionPlayer(props: {
  wasmUrl: string;
  projectUrl: string;
  captions?: boolean;
  onReady?: (player: Player) => void;
}) {
  const hostRef = useRef<HTMLDivElement>(null);
  const playerRef = useRef<Player | null>(null);

  useEffect(() => {
    if (!hostRef.current) return;
    const player = createPlayer(hostRef.current, {
      wasmUrl: props.wasmUrl,
      projectUrl: props.projectUrl,
      captions: props.captions ?? true,
      deepLink: true,
    });
    playerRef.current = player;
    let cancelled = false;
    player.ready
      .then(() => {
        if (!cancelled) props.onReady?.(player);
      })
      .catch(() => {
        /* the player renders its own error overlay */
      });
    return () => {
      cancelled = true;
      player.dispose();
      playerRef.current = null;
    };
    // Re-create only when the media identity changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.wasmUrl, props.projectUrl]);

  return <div ref={hostRef} style={{ width: "100%", aspectRatio: "16 / 9" }} />;
}
