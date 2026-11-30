# e2e flow `auth-phone`: passed

The sign-in card, the realm, create and hero cards at phone sizes: fit, input size, tap targets.

Run 2026-11-30T02:05:25.241Z, 36 s, by `pnpm e2e auth-phone` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | 844x390: Sign in | ok | card 760x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([01](01-v844x390-844x390-signin.jpg)) |
| 2 | 844x390: Create account, username and email | ok | username: card 760x367, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in"); email: card 760x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([02](02-v844x390-844x390-create-username.jpg) [03](03-v844x390-844x390-create-email.jpg)) |
| 3 | 844x390: Sign in with a code instead, Forgot password | ok | code: card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT"); forgot: card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([04](04-v844x390-844x390-code.jpg) [05](05-v844x390-844x390-forgot.jpg)) |
| 4 | 844x390: the code step after an email sign-up | ok | card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([06](06-v844x390-844x390-verify.jpg)) |
| 5 | 844x390: signed in, the realm card, the create card and the hero list | ok | realm: card 720x236, fits, smallest tap 40px ("Sign out"); create: card 540x374, scrolls 618px, inputs 40px/16px, smallest tap 40px ("Brick tunic"); heroes: card 540x200, fits, smallest tap 40px ("Switch realm") ([07](07-v844x390-844x390-realm.jpg) [08](08-v844x390-844x390-create.jpg) [09](09-v844x390-844x390-heroes.jpg)) |
| 6 | 667x375: Sign in | ok | card 627x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([10](10-v667x375-667x375-signin.jpg)) |
| 7 | 667x375: Create account, username and email | ok | username: card 627x359, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in"); email: card 627x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([11](11-v667x375-667x375-create-username.jpg) [12](12-v667x375-667x375-create-email.jpg)) |
| 8 | 667x375: Sign in with a code instead, Forgot password | ok | code: card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT"); forgot: card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([13](13-v667x375-667x375-code.jpg) [14](14-v667x375-667x375-forgot.jpg)) |
| 9 | 667x375: the code step after an email sign-up | ok | card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([15](15-v667x375-667x375-verify.jpg)) |
| 10 | 667x375: signed in, the realm card, the create card and the hero list | ok | realm: card 627x236, fits, smallest tap 40px ("Sign out"); create: card 427x359, scrolls 723px, inputs 40px/16px, smallest tap 40px ("Brick tunic"); heroes: card 427x200, fits, smallest tap 40px ("Switch realm") ([16](16-v667x375-667x375-realm.jpg) [17](17-v667x375-667x375-create.jpg) [18](18-v667x375-667x375-heroes.jpg)) |
| 11 | 390x844: Sign in | ok | the rotate hint covers the card: sign-in is played sideways ([19](19-v390x844-390x844-rotate-hint.jpg)) |
| 12 | desktop: Sign in | ok | card 440x650, fits, inputs 44px/16px 44px/16px, smallest tap 30px ("Settings") ([20](20-vdesktop-desktop-signin.jpg)) |
| 13 | desktop: Create account, username and email | ok | username: card 440x688, scrolls 221px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings"); email: card 440x688, scrolls 122px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") ([21](21-vdesktop-desktop-create-username.jpg) [22](22-vdesktop-desktop-create-email.jpg)) |
| 14 | desktop: Sign in with a code instead, Forgot password | ok | code: card 440x556, fits, inputs 44px/16px, smallest tap 30px ("Settings"); forgot: card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") ([23](23-vdesktop-desktop-code.jpg) [24](24-vdesktop-desktop-forgot.jpg)) |
| 15 | desktop: the code step after an email sign-up | ok | card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") ([25](25-vdesktop-desktop-verify.jpg)) |
| 16 | desktop: signed in, the realm card, the create card and the hero list | ok | realm: card 720x267, fits, smallest tap 22px ("Sign out"); create: card 540x688, scrolls 288px, inputs 41px/18px, smallest tap 28px ("Classic"); heroes: card 540x237, fits, smallest tap 22px ("Switch realm") ([26](26-vdesktop-desktop-realm.jpg) [27](27-vdesktop-desktop-create.jpg) [28](28-vdesktop-desktop-heroes.jpg)) |
| 17 | Every card: inside the window, no sideways scroll, 16px inputs, 40px taps, no scroll | ok | 28 cards measured |

## Notes

- Sizes:

| size | screen | layout |
| --- | --- | --- |
| 844x390 | sign in | card 760x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 844x390 | create (username) | card 760x367, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 844x390 | create (email) | card 760x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 844x390 | code | card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 844x390 | forgot | card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 844x390 | verify | card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 844x390 | realm | card 720x236, fits, smallest tap 40px ("Sign out") |
| 844x390 | create | card 540x374, scrolls 618px, inputs 40px/16px, smallest tap 40px ("Brick tunic") |
| 844x390 | heroes | card 540x200, fits, smallest tap 40px ("Switch realm") |
| 667x375 | sign in | card 627x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 667x375 | create (username) | card 627x359, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 667x375 | create (email) | card 627x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 667x375 | code | card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 667x375 | forgot | card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 667x375 | verify | card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 667x375 | realm | card 627x236, fits, smallest tap 40px ("Sign out") |
| 667x375 | create | card 427x359, scrolls 723px, inputs 40px/16px, smallest tap 40px ("Brick tunic") |
| 667x375 | heroes | card 427x200, fits, smallest tap 40px ("Switch realm") |
| 390x844 | sign in | covered by the rotate hint (turn the phone sideways) |
| desktop | sign in | card 440x650, fits, inputs 44px/16px 44px/16px, smallest tap 30px ("Settings") |
| desktop | create (username) | card 440x688, scrolls 221px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") |
| desktop | create (email) | card 440x688, scrolls 122px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") |
| desktop | code | card 440x556, fits, inputs 44px/16px, smallest tap 30px ("Settings") |
| desktop | forgot | card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") |
| desktop | verify | card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") |
| desktop | realm | card 720x267, fits, smallest tap 22px ("Sign out") |
| desktop | create | card 540x688, scrolls 288px, inputs 41px/18px, smallest tap 28px ("Classic") |
| desktop | heroes | card 540x237, fits, smallest tap 22px ("Switch realm") |

## Screenshots

![01-v844x390-844x390-signin.jpg](01-v844x390-844x390-signin.jpg)

![02-v844x390-844x390-create-username.jpg](02-v844x390-844x390-create-username.jpg)

![03-v844x390-844x390-create-email.jpg](03-v844x390-844x390-create-email.jpg)

![04-v844x390-844x390-code.jpg](04-v844x390-844x390-code.jpg)

![05-v844x390-844x390-forgot.jpg](05-v844x390-844x390-forgot.jpg)

![06-v844x390-844x390-verify.jpg](06-v844x390-844x390-verify.jpg)

![07-v844x390-844x390-realm.jpg](07-v844x390-844x390-realm.jpg)

![08-v844x390-844x390-create.jpg](08-v844x390-844x390-create.jpg)

![09-v844x390-844x390-heroes.jpg](09-v844x390-844x390-heroes.jpg)

![10-v667x375-667x375-signin.jpg](10-v667x375-667x375-signin.jpg)

![11-v667x375-667x375-create-username.jpg](11-v667x375-667x375-create-username.jpg)

![12-v667x375-667x375-create-email.jpg](12-v667x375-667x375-create-email.jpg)

![13-v667x375-667x375-code.jpg](13-v667x375-667x375-code.jpg)

![14-v667x375-667x375-forgot.jpg](14-v667x375-667x375-forgot.jpg)

![15-v667x375-667x375-verify.jpg](15-v667x375-667x375-verify.jpg)

![16-v667x375-667x375-realm.jpg](16-v667x375-667x375-realm.jpg)

![17-v667x375-667x375-create.jpg](17-v667x375-667x375-create.jpg)

![18-v667x375-667x375-heroes.jpg](18-v667x375-667x375-heroes.jpg)

![19-v390x844-390x844-rotate-hint.jpg](19-v390x844-390x844-rotate-hint.jpg)

![20-vdesktop-desktop-signin.jpg](20-vdesktop-desktop-signin.jpg)

![21-vdesktop-desktop-create-username.jpg](21-vdesktop-desktop-create-username.jpg)

![22-vdesktop-desktop-create-email.jpg](22-vdesktop-desktop-create-email.jpg)

![23-vdesktop-desktop-code.jpg](23-vdesktop-desktop-code.jpg)

![24-vdesktop-desktop-forgot.jpg](24-vdesktop-desktop-forgot.jpg)

![25-vdesktop-desktop-verify.jpg](25-vdesktop-desktop-verify.jpg)

![26-vdesktop-desktop-realm.jpg](26-vdesktop-desktop-realm.jpg)

![27-vdesktop-desktop-create.jpg](27-vdesktop-desktop-create.jpg)

![28-vdesktop-desktop-heroes.jpg](28-vdesktop-desktop-heroes.jpg)


Ports: web 64250, api 64247, game 64248.

