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

## Principles

**A channel is a user-owned switch.** Once created, its importance can only be changed by the user, so
every app sharing one channel loses all its notifications together. → Give each kind of interruption
its own channel and choose importance once.

**Importance is fixed at creation, not at send time.** The platform records the channel's behaviour the
first time it exists and the app cannot raise it later. → Decide importance from what the notification
is for before shipping the channel.

**A permission asked before the value is visible is a denial.** Android 13+ requires the runtime grant,
and a first-launch prompt carries no reason to say yes. → Ask at the moment the user follows something
and can see what they would gain.

**A tap promises a destination.** A `PendingIntent` carrying only the launcher opens the app's home, so
the notification names one thing and delivers another. → Put the item's URI in the intent and give Back
a stack to return to.

**A progress update replaces the previous one by id.** Reusing one id across conversations collapses
them; reusing one across progress is what makes it an update. → Choose the id from what the
notification represents and keep the collapsed title short.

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
