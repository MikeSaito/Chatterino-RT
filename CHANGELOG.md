# Changelog

## 2.1.2

- Check your saved Twitch session at startup and every hour. If access expires or is revoked, the app prompts you to sign in again. Temporary network errors and rate limits keep you signed in.
- Show free trial subscriptions in chat and use the original event type for shared chat notices.
- Update Tokio, the file dialog library and Fluent UI theme tokens.

## 2.1.1

- Update the chat renderer to PixiJS 8.23.0 and the in-app updater to Tauri Updater 2.14.1.
- Update the cookie library to 0.18.3. The security issue fixed in this version does not affect Windows.

## 2.1.0

- Add a compact restart icon in the video's top-right corner to reconnect the Twitch player and discard accumulated buffering. Playback restarts muted. Exit Twitch fullscreen to use the icon.
- Show available updates in an in-app notification with Download and install and Later actions.
- Display download progress, signature verification, installation, and errors while updating. Downloads without a known size show the received byte count.
- Show a themed loading screen before chat initialization, with a retry action when startup fails.

## 2.0.0

- Updated chat themes, channel tabs, message actions, and the Settings preview.
- Reduced memory use and rendering work when scrolling long or media-heavy chat histories.
- Fixed missing one-word messages and clip thumbnails. Incoming Twitch GIFs play inline.
- Fixed Settings preview, save, and cancel. Context-menu search uses DuckDuckGo unless you configure another engine.
- Moved AutoMod to Twitch EventSub and fixed moderation reconnects. Sign in again if the app prompts for additional permissions.
- Removed unsupported Twitch message pins, polls, predictions, and GIF sending controls.
- Updated Rustls and removed unused ZIP support from the Windows updater.

## 1.1.7

- Refresh the Dark and Light palettes, channel tabs, header, composer, reply preview, empty state, and send-status cards.
- Remove the duplicated app name from the toolbar; the native window title retains the name.
- Keep chat controls usable at the minimum window size, with scrolling channel tabs and a bounded channel menu.
- Recalculate the scrollbar thumb and highlight marks when its track changes size, including window and composer resizing.
- Constrain the chat canvas to its host while the renderer completes a deferred resize.
- Expand browser checks across all four themes, both layouts, minimum sizes, 150% display scaling, Russian labels, long tab lists, keyboard focus, and send states.
- Include dependency updates merged since 1.1.6, with full Rust, JavaScript, browser, and production-build validation.

## 1.1.6

- Keep independent message drafts, reply targets, and cursor selections for each channel.
- Restore drafts and reading positions after restart, alongside the existing open-channel and active-tab restoration.
- Show per-channel send status with retry of the original failed message while preserving newer edits.
- Wait for the actual IRC socket write before clearing an accepted draft; label IRC sends as unconfirmed by Twitch.
- Cancel queued sends after 30 seconds or channel/account changes. Do not replay an uncertain IRC write or Helix POST after a lost response.
- Add bounded, opt-in performance measurements for message processing, time to the next renderer frame, frame intervals, layout/scroll work, and available JavaScript heap usage.
- Add browser integration checks for tab switching, asynchronous sends, retries, reply restoration, tab closure, and restart, plus reproducible 50/200-message-per-second load checks in CI and release validation.

## 1.1.5

- Preserve message drafts and reply targets when sending fails or the draft is edited during an in-flight send.
- Bind composer sends to the channel selected when submitting the message.
- Report Helix send failures and rate-limit rejections to the composer instead of treating them as success.
- Keep Twitch message IDs for messages sent through Helix so replies and deletion events address the correct message.
- Pace queued IRC messages with the shared account rate limiter, including after reconnecting.
- Retry failed chat IPC subscriptions automatically and recover messages received during the outage.
- Add regression coverage for draft preservation, production IPC recovery, Helix results, and IRC queue pacing.
