# Live as a chat screen: mock-up (2026-12-03)

The design of T151, T152 and T153 (PRD FR-151 to FR-153, question 52). The owner said yes to it on 2026-12-03 ("Q4 yes").
All text in it is made up. `mockup.html` runs by itself in a browser; it takes its fonts from `web/src/fonts/`.

| File | Shows |
|---|---|
| `mockup.html` | The whole screen. The strip on top is not part of the app: it switches between "Asks permission" and "Working" (also `#ask`, `#working`) |
| `desktop-1280-whole-chat.png`, `phone-375-whole-chat.png` | The whole conversation while Claude works, in a window made taller than a real one |
| `desktop-1280-asks-permission.png`, `phone-375-asks-permission.png` | A real window size, with a permission card above the message box |

**What the mock-up does not show.** An app session only: the message box of a terminal session (reply, queue, answer bridge off, idle) is not drawn, nor are question and plan cards, *Details* when open, and past sessions. Those parts follow the guides.

**Where the guides win over the mock-up.** Colours, sizes and spaces come from `web/src/tokens.css`. The mock-up's own CSS is a sketch: do not copy its literals (bubble and box corners, code size). The app is dark only. On a touch screen or under 40rem every control is 44 px high, also where the mock-up is smaller.

**Owner's decisions**: all three tickets; a closed step shows only the first word of a command; links in Claude's text are text, not clickable, at first; a narrow session list stays beside the chat. Everything else here is the Supervisor's choice.
