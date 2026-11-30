# Rotate hint: the rotation-lock card

Screenshots of `#rotate-hint` (touch-ui.tsx) with its "Turned it and nothing changed?" card, taken 2026-11-30 against
the production web build (`pnpm --filter web build`, `vite preview`, `/play/?touch=1`) in headless Chrome with touch
emulation at device scale 2, an iPhone (iOS 18 Safari) or a Pixel 8 (Android 14 Chrome) user agent, Vietnamese
(`vi-*`) and English (`en-*`). Taken 5.5 s after the hint showed, when the card's red-ink mark has run; the
`-before-mark` shot is 0.5 s in. Nothing scrolls at any size (`scrollHeight` = `clientHeight`; card bottom in px):

| Size | iOS vi | Android vi | iOS en | Android en |
| ---- | ------ | ---------- | ------ | ---------- |
| 390x844 | 605 / 844 | 584 / 844 | 616 / 844 | 584 / 844 |
| 375x667 | 499 / 667 | 478 / 667 | 510 / 667 | 478 / 667 |
| 320x568 | 450 / 568 | 435 / 568 | 460 / 568 | 428 / 568 |

- iOS: [390x844](vi-ios-390x844.jpg) ([before the mark](vi-ios-390x844-before-mark.jpg)), [375x667](vi-ios-375x667.jpg),
  [320x568](vi-ios-320x568.jpg); English [390x844](en-ios-390x844.jpg), [375x667](en-ios-375x667.jpg),
  [320x568](en-ios-320x568.jpg)
- Android: [390x844](vi-android-390x844.jpg), [375x667](vi-android-375x667.jpg), [320x568](vi-android-320x568.jpg);
  English [390x844](en-android-390x844.jpg), [375x667](en-android-375x667.jpg), [320x568](en-android-320x568.jpg)

`pnpm e2e mobile` step 1 checks the card at 390x844 (Android steps off an iPhone, inside the screen unscrolled).
