---
id: notifications
component: notifications
domain: android
summary: One channel per kind of interruption, importance chosen once, and a tap that opens the thing the notification names.
load_when: Adding a notification, or users are turning them off — "we shipped notifications and everyone disabled them".
bends_when: the user muted the channel — the app cannot re-enable it, and the feature stops silently
sources: [android-notifications, target-sdk, proandroiddev, android-weekly]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## What good looks like

Each kind of notification has its own channel, and the user can turn one off without losing the others. Importance matches what the notification is for. Tapping opens the exact item, and the back stack behind it is the one the user expects.

## How to

1. Create channels at first launch, one per kind — messages, reminders, promotions, system status. A single "general" channel means a user who mutes marketing loses their security alerts too.
2. Set importance deliberately: `IMPORTANT` for messages a person is waiting on, `DEFAULT` for timely but not urgent, `LOW` for ambient. Importance cannot be raised after the channel is created, only the user can.
3. Request `POST_NOTIFICATIONS` at the moment the value is obvious — after the user follows something — not on first launch. Android 13+ requires the runtime grant.
4. Group related notifications with a summary notification, and use `setGroupAlertBehavior` so a burst does not buzz five times.
5. Put the target in the `PendingIntent`: a deep link URI plus a `TaskStackBuilder`, so Back goes to the app's home rather than out.
6. Keep the small icon monochrome and the content title short; the expanded view is for detail, the collapsed one is the only one most users see.
7. Update in place with the same notification id for progress; use a distinct id per conversation, never a single global id.

## Worked example

```kotlin
val intent = PendingIntent.getActivity(
  context, 0,
  Intent(context, MainActivity::class.java)
    .setData("app://messages/$threadId".toUri()),
  PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
)
```

The `setData` is what makes the intent unique — without it every notification reuses the first one's extras.

## Variations

- **Foreground service notifications** are mandatory and non-dismissable while the service runs; the channel belongs to the service, not the app's marketing channel.
- **Messaging style** (`NotificationCompat.MessagingStyle`) renders a conversation properly and is what users expect from chat.
- **Bubbles** and **conversation shortcuts** surface a thread above other notifications, at the cost of extra configuration and user opt-in.
- **Silent updates** (`setOnlyAlertOnce`, `setSilent`) suit progress and status; they are the alternative to a channel with no importance.

## Where this bends

Assumes the channel is yours. The user can mute it and the app cannot re-enable it, so the feature stops silently. `android-notifications`

## Signals you got it wrong

- One channel for everything, so muting promotions also silences a payment failure.
- The permission prompt on first launch, before the user knows what the app does.
- A tap that opens the home screen instead of the message, because the intent carried no data URI.
- Every notification sharing one id, so the second replaces the first.
- A foreground service notification that says "running" with no action and no way to stop it.
