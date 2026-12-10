# Zapfast desktop UX plan

## Goal

Make Zapfast immediately familiar to someone who uses WhatsApp Web or WhatsApp Desktop. A person should be able to find an unread chat, understand where they left off, reply or share a file, and return to the inbox without learning a new navigation model. Use Zapfast’s own typography, color tokens, icons, and artwork. The design target is familiarity through behavior and hierarchy.

Start with the native Linux workflow and carry the same interaction rules through Windows and macOS. The first milestone covers the inbox, the thread, the composer, and the transitions between them. Calls, Updates, Communities, and account management need coherent entry points in this milestone. Their individual screens can follow after the core chat workflow is validated.

## Research and evidence

| Reference | Observed or documented | Design implication |
| --- | --- | --- |
| [WhatsApp for Windows](https://about.fb.com/news/2023/03/faster-speeds-improved-calling-whatsapp-desktop/) | Meta describes an interface familiar to mobile users. The launch image shows a slim navigation rail next to a chat list with search and Archived near the top. An active conversation sits beside it. | Keep a restrained rail and give the inbox a stable location. Provide Archived as an inbox destination with a clear return path. |
| [WhatsApp for Mac](https://about.fb.com/news/2023/08/new-whatsapp-app-for-mac-group-calling/) | The launch image also shows a narrow rail, recognizable rows, and unread indicators. Meta explicitly documents dropping files into a chat and seeing more chat history on a large screen. | Treat desktop file sharing and information density as core interactions. Respect native window controls and platform modifier keys. |
| [WhatsApp Chat Filters](https://about.fb.com/news/2024/04/whatsapp-chat-filters/) | The original documented set places All, Unread, and Groups above the list. Unread includes conversations manually marked unread. Groups includes group chats within Communities. | Keep filter results predictable and distinguish filtering the inbox from searching message history. Preserve Zapfast’s synced Favorites alongside the familiar filters. |
| [WhatsApp Web calling](https://about.fb.com/news/2026/07/whatsapp-web-calling-new-features/) | Meta documents in-browser calling, a dedicated Calls tab, and a gradual rollout. | Keep Calls discoverable at the top level and expose in-thread call controls according to Zapfast’s capabilities. Verify feature availability on the reference client before evaluating parity. |
| [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/) | Keyboard operation, visible focus, contrast, and usable targets make dense interfaces easier to operate. | Use the relevant criteria as acceptance benchmarks for the native UI. Check equivalent accessible names, focus, contrast, and target sizes in the actual desktop app. |

Research reviewed December 10, 2026. The comparison uses Meta’s public launch screenshots and published feature descriptions, Zapfast’s saved light screenshot, the rendered offline dark demo, and source inspection at `1f1a0e5`. The official images are dated references. A live signed-in WhatsApp session was outside this review, so exact contemporary control order and rollout-dependent behavior are open questions. Specific recommendations below are Zapfast design decisions unless the evidence table documents the behavior. Before locking layout details, record the date, platform, client version, and availability of each reference feature during a manual comparison.

## Current app and highest-impact gaps

- **Three competing ways to navigate.** The demo has a 52-point rail, a chat header with its own actions, and a scrolling row of filter chips. At the default 1180×780 capture, the next chip is clipped after Favorites. Favorites also has a separate rail destination. Keep rail destinations for major sections, inbox tools in the chat header, and filtering above the results. [Rail](src/ui/rail.rs) · [Chat list](src/ui/chats.rs)
- **The thread is recognizable but busy.** The demo already has aligned inbound and outbound messages, quoted previews, reactions, delivery ticks, and audio waveforms. Strong wallpaper and nested fills around rich cards compete with those cues. Start with theme contrast, spacing, grouping, and metadata before touching interaction logic. [Conversation](src/ui/conversation.rs) · [Theme](src/theme.rs)
- **Several capabilities already exist.** The composer has attachment tools, a voice/send affordance, reply state, and a shortcut hint. Search and info have docked and overlay variants. Drafts already persist per chat. Build on those primitives and tighten their transitions. [Search pane](src/ui/pane.rs) · [Info pane](src/ui/info.rs) · [Drafts](src/archive/drafts.rs)

## Implementation sequence

### 1. Stabilize the inbox and navigation

- Give the rail a short set of top-level destinations. Give Chat filters one primary entry point above the list and place Archived inside the inbox. Keep account switching and Settings in the lower rail. Expose secondary filter and list options through a labeled, keyboard-accessible overflow. Use the current actions and selection state in `ui/rail.rs`, `ui/chats.rs`, and `app.rs`.
- Prototype **All · Unread · Favorites · Groups**. At narrow widths preserve All and Unread, plus a labeled overflow that exposes the current filter even when that filter moves into the menu. Preserve existing Private, labels, and other filters in overflow. Track the selected chip and result scope consistently across resizes. Reuse synced Favorites and current archive/privacy rules.
- Put the chat name and one-line preview in a consistent column. Reserve space for time and unread state. Use a quieter selected-row fill, a visible keyboard outline, and accessible unread labels. Make drafting, typing, sending, muted, and unread states independently understandable. Leave the open chat in place if reading it changes the active Unread results. Retain chat-list scroll and focused row when returning from a thread.
- Separate **Search chats** in the inbox from **Search in chat** in the thread. Keep clear-query and Escape behavior predictable. Show which scope is active and return focus to the element that launched a search.

**Exit check.** Open an unread group using search, a filter, and keyboard navigation on separate runs. Resize with a secondary filter active. Verify the visible filter, result scope, and chosen conversation stay consistent each time.

### 2. Refine conversation reading

- Keep the top bar anchored with contact or group identity as the entry to details. Keep search and available calling actions discoverable. Place secondary commands in the thread menu, with accessible labels on icon controls.
- Use a quieter original wallpaper and make text the highest-contrast content. Group adjacent messages based on sender and sequence, with clear date and unread dividers. Give timestamps, edited state, delivery and retry status a stable trailing position that can wrap for narrow, localized, or right-to-left text. Check attachments, replies, link previews, voice notes, and reactions against the same rules.
- Treat scroll as part of reading state. Preserve the message anchor through image loading, resizing, pane changes, and history prepend. Auto-follow new messages when already at the end. When reading older content, keep the viewport anchored and show a jump-to-latest control with a new-message indication. Preserve existing read receipt and account boundaries.
- Reuse the rendering, geometry, and virtualization machinery in `ui/conversation.rs` and `theme.rs`. Land grouping and spacing in a small reviewable change before changing cards or changing scroll behavior.

**Exit check.** Read older history in a long group while new messages arrive. Verify the same message stays anchored, the jump control works, and failed delivery remains distinguishable from a successful send without relying on color.

### 3. Make reply, attachments, and return paths predictable

- Keep the composer visually anchored with attachment and emoji entry points, the text field, and a voice/send control. Move the persistent formatting and shortcut strip into contextual help or the existing shortcut UI. Preserve the configured send/newline binding, IME composition, and pasted images.
- Put reply quotes and pending attachments directly above the editor with explicit cancel actions. Drop into the active chat to open a review before sending. Preserve the typed draft on cancel and return focus to the editor. Check slow uploads, unsupported files, and account switches during review. Reuse `ui/attachment_preview.rs`, composer actions, and per-chat draft storage.
- On wide windows, dock search and info while the composer and message history remain usable. On narrow windows, reuse the overlay or one-pane flow and provide a visible Back or Close action. Make Escape dismiss the innermost layer first. Detail dismissal restores focus and scroll to its origin. Returning to the inbox restores list position and selection. Reuse `ui/pane.rs`, `ui/info.rs`, `ui/focus.rs`, and current overlay handling.
- Extend the same rules to alternate states after the core flow lands. Cover new chat, empty inbox, archived chats, loading history, offline/reconnecting, media download failures, and unlinked startup. Each state should make the next available action clear.

**Exit check.** Search inside a group, jump to a result, quote it, type a draft, add a file, cancel review, reopen it, and send. Repeat after resizing from wide to narrow. Verify that drafts and unsent files remain bound to their originating chat and account.

## Validation and rollout

1. **Capture the baseline.** Use the existing [offline demo](DEMO.md). Compare chat, chat in light mode, composer tools, media, and RTL. Use 1180×780 as the baseline and add compact (800×650) and wide (1440×900) captures in logical points where supported. Attach captures to the review. Use only synthetic content.
2. **Validate by task before visual polish.** Have at least five people familiar with WhatsApp try the same inbox-to-reply tasks on baseline and prototype. Alternate which version people see first. Record time, wrong turns, completion, and where people expect the next control to be. Aim for at least four of five completing the core flow without prompting, fewer wrong turns than baseline, and zero lost drafts or unintended sends. Treat the sample as directional.
3. **Exercise keyboard and accessibility.** Use Tab and Shift+Tab, arrows, Enter, Escape, and the native screen reader on at least one desktop per supported platform before release. Confirm names and states for rail actions, filter selection, unread counts, delivery failures, and modal dismissal. Check focus visibility and order, enlarged text and high DPI, dark and light palettes, long translations, and RTL. Aim for 4.5:1 normal text contrast, 3:1 for large text and meaningful control boundaries, and 24×24 logical-point targets or equivalent spacing as practical accessibility benchmarks. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
4. **Use existing automated coverage.** Run the default and all-features suites from [CONTRIBUTING.md](CONTRIBUTING.md). Extend targeted cases only where behavior changes. Start with the unread selection and narrow rail tests in [src/demo.rs](src/demo.rs), the search/Escape case in [src/demo/tour.rs](src/demo/tour.rs), and the restart test in [src/archive/drafts.rs](src/archive/drafts.rs). Check long-thread scroll and screenshot results on Linux, and use native Windows and macOS builds for title bars, keyboard modifiers, drag-and-drop, and screen reader behavior.
5. **Ship in three reviewable slices.** Land inbox and navigation first, then thread readability, then composer and panel transitions. Keep UI actions routed through the existing app model and protect account isolation and read-state semantics. Record baseline and after results for each slice, with a separate review for visual polish once the tasks pass.
