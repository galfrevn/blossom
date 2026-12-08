"use client";

import { useInView } from "motion/react";
import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import { Guide, type Progress } from "./guide";
import { Notch } from "./notch";
import { initialPreferences, type Preferences } from "./preferences";
import { type DemoAction, initialState, modeOf, reduce } from "./state";
import { Workspace } from "./workspace";

const tick = 1000;

function progressOf(action: DemoAction): keyof Progress | undefined {
  if (action.type === "launch") {
    return "hasLaunched";
  }
  if (action.type === "answer") {
    return "hasAnswered";
  }
  if (action.type === "open" && action.panel.kind !== "none") {
    return "hasPeeked";
  }
  return undefined;
}

export function HeroDemo() {
  const [state, dispatch] = useReducer(reduce, initialState);
  const stage = useRef<HTMLDivElement>(null);
  const isVisible = useInView(stage, { amount: 0.3 });
  const [width, setWidth] = useState(1200);
  const [progress, setProgress] = useState<Progress>({
    hasLaunched: false,
    hasPeeked: false,
    hasAnswered: false,
    hasArranged: false,
  });
  const [preferences, setPreferences] = useState<Preferences>(initialPreferences);

  useEffect(() => {
    if (!isVisible) {
      return;
    }
    const timer = window.setInterval(() => dispatch({ type: "tick" }), tick);
    return () => window.clearInterval(timer);
  }, [isVisible]);

  useEffect(() => {
    const element = stage.current;
    if (element === null) {
      return;
    }
    const observer = new ResizeObserver(() => setWidth(element.offsetWidth));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const act = useCallback((action: DemoAction) => {
    const reached = progressOf(action);
    if (reached !== undefined) {
      setProgress((current) => ({ ...current, [reached]: true }));
    }
    dispatch(action);
  }, []);

  const arranged = useCallback(
    () => setProgress((current) => ({ ...current, hasArranged: true })),
    [],
  );

  return (
    <div className="flex flex-col gap-6">
      <div data-surface="dark" className="rounded-notch bg-black p-2 sm:p-3">
        <div
          ref={stage}
          className="relative min-h-[520px] overflow-hidden rounded-card bg-sand sm:min-h-[600px] lg:min-h-[680px]"
        >
          <Notch
            state={state}
            mode={modeOf(state, preferences)}
            preferences={preferences}
            stageWidth={width}
            dispatch={act}
          />
          <Workspace
            state={state}
            preferences={preferences}
            dispatch={act}
            onPreferences={setPreferences}
            onArranged={arranged}
          />
        </div>
      </div>
      <Guide progress={progress} />
    </div>
  );
}
