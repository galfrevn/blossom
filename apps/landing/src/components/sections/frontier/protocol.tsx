"use client";

import { AnimatePresence, motion } from "motion/react";
import { useEffect, useState } from "react";

const messages = [
  { direction: "→", text: '{"id":1,"method":"initialize","params":{"protocolVersion":1}}' },
  { direction: "←", text: '{"id":1,"result":{"protocolVersion":1,"manifest":{…}}}' },
  { direction: "←", text: '{"method":"session/update","params":{"sessionId":"s1",…}}' },
  { direction: "←", text: '{"id":7,"method":"session/request_permission","params":{…}}' },
  {
    direction: "→",
    text: '{"id":7,"result":{"outcome":{"outcome":"selected","optionId":"allow"}}}',
  },
  { direction: "←", text: '{"method":"session/update","params":{"sessionId":"s1",…}}' },
];

const shown = 4;
const pace = 1400;

export function ProtocolVisual() {
  const [cursor, setCursor] = useState(shown);

  useEffect(() => {
    const timer = window.setInterval(() => setCursor((value) => value + 1), pace);
    return () => window.clearInterval(timer);
  }, []);

  const lines = Array.from({ length: shown }, (_, index) => {
    const position = cursor - shown + index;
    return { position, message: messages[position % messages.length] };
  });

  return (
    <div
      data-surface="dark"
      className="w-full overflow-hidden rounded-window bg-black px-4 py-5 font-mono text-product-small shadow-window"
    >
      <p className="mb-3 font-sans text-white/45">adapter · stdio · JSON-RPC 2.0</p>
      <ul className="relative flex flex-col gap-2">
        <AnimatePresence initial={false} mode="popLayout">
          {lines.map(({ position, message }) =>
            message === undefined ? null : (
              <motion.li
                key={position}
                layout
                initial={{ opacity: 0, y: 6 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.25 }}
                className="flex gap-2"
              >
                <span className={message.direction === "→" ? "text-accent" : "text-success"}>
                  {message.direction}
                </span>
                <span className="truncate text-white/80">{message.text}</span>
              </motion.li>
            ),
          )}
        </AnimatePresence>
      </ul>
    </div>
  );
}
