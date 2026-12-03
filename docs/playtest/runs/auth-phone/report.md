# e2e flow `auth-phone`: passed

The sign-in card, the realm, create and hero cards at phone sizes: fit, input size, tap targets.

Run 2026-12-03T19:02:50.318Z, 34 s, by `pnpm e2e auth-phone` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | 844x390: Sign in | ok | 0.8 s | card 760x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([01](01-v844x390-844x390-signin.jpg)) |
| 2 | 844x390: Create account, username and email | ok | 1.0 s | username: card 760x345, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in"); email: card 760x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([02](02-v844x390-844x390-create-username.jpg) [03](03-v844x390-844x390-create-email.jpg)) |
| 3 | 844x390: Sign in with a code instead, Forgot password | ok | 0.9 s | code: card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT"); forgot: card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([04](04-v844x390-844x390-code.jpg) [05](05-v844x390-844x390-forgot.jpg)) |
| 4 | 844x390: the code step after an email sign-up | ok | 2.4 s | card 760x249, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([06](06-v844x390-844x390-verify.jpg)) |
| 5 | 844x390: signed in, the realm card, the create card and the hero list | ok | 3.7 s | realm: card 720x236, fits, smallest tap 44px ("Settings"); create: card 540x374, fits, inputs 40px/16px, smallest tap 40px ("Settings"); heroes: card 540x242, fits, smallest tap 44px ("Settings") ([07](07-v844x390-844x390-realm.jpg) [08](08-v844x390-844x390-create.jpg) [09](09-v844x390-844x390-heroes.jpg)) |
| 6 | 667x375: Sign in | ok | 0.8 s | card 627x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([10](10-v667x375-667x375-signin.jpg)) |
| 7 | 667x375: Create account, username and email | ok | 0.8 s | username: card 627x359, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in"); email: card 627x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") ([11](11-v667x375-667x375-create-username.jpg) [12](12-v667x375-667x375-create-email.jpg)) |
| 8 | 667x375: Sign in with a code instead, Forgot password | ok | 0.9 s | code: card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT"); forgot: card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([13](13-v667x375-667x375-code.jpg) [14](14-v667x375-667x375-forgot.jpg)) |
| 9 | 667x375: the code step after an email sign-up | ok | 2.4 s | card 627x286, fits, inputs 40px/16px, smallest tap 40px ("INPUT") ([15](15-v667x375-667x375-verify.jpg)) |
| 10 | 667x375: signed in, the realm card, the create card and the hero list | ok | 3.5 s | realm: card 627x236, fits, smallest tap 44px ("Settings"); create: card 427x359, fits, inputs 40px/16px, smallest tap 40px ("Settings"); heroes: card 427x242, fits, smallest tap 44px ("Settings") ([16](16-v667x375-667x375-realm.jpg) [17](17-v667x375-667x375-create.jpg) [18](18-v667x375-667x375-heroes.jpg)) |
| 11 | 390x844: Sign in | ok | 0.8 s | card 350x526, fits, inputs 44px/16px 44px/16px, smallest tap 40px ("Sign in") ([19](19-v390x844-390x844-signin.jpg)) |
| 12 | 390x844: Create account, username and email | ok | 0.9 s | username: card 350x660, fits, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in"); email: card 350x578, fits, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") ([20](20-v390x844-390x844-create-username.jpg) [21](21-v390x844-390x844-create-email.jpg)) |
| 13 | 390x844: Sign in with a code instead, Forgot password | ok | 0.9 s | code: card 350x433, fits, inputs 44px/16px, smallest tap 40px ("Back to sign in"); forgot: card 350x523, fits, inputs 44px/16px, smallest tap 40px ("Back to sign in") ([22](22-v390x844-390x844-code.jpg) [23](23-v390x844-390x844-forgot.jpg)) |
| 14 | 390x844: the code step after an email sign-up | ok | 2.3 s | card 350x501, fits, inputs 44px/16px, smallest tap 40px ("Back to sign in") ([24](24-v390x844-390x844-verify.jpg)) |
| 15 | 390x844: signed in, the realm card, the create card and the hero list | ok | 3.5 s | realm: card 350x236, fits, smallest tap 44px ("Settings"); create: card 358x574, fits, inputs 40px/16px, smallest tap 40px ("Settings"); heroes: card 374x242, fits, smallest tap 44px ("Settings") ([25](25-v390x844-390x844-realm.jpg) [26](26-v390x844-390x844-create.jpg) [27](27-v390x844-390x844-heroes.jpg)) |
| 16 | desktop: Sign in | ok | 0.8 s | card 440x650, fits, inputs 44px/16px 44px/16px, smallest tap 30px ("Settings") ([28](28-vdesktop-desktop-signin.jpg)) |
| 17 | desktop: Create account, username and email | ok | 0.8 s | username: card 440x688, scrolls 201px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings"); email: card 440x688, scrolls 115px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") ([29](29-vdesktop-desktop-create-username.jpg) [30](30-vdesktop-desktop-create-email.jpg)) |
| 18 | desktop: Sign in with a code instead, Forgot password | ok | 0.8 s | code: card 440x556, fits, inputs 44px/16px, smallest tap 30px ("Settings"); forgot: card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") ([31](31-vdesktop-desktop-code.jpg) [32](32-vdesktop-desktop-forgot.jpg)) |
| 19 | desktop: the code step after an email sign-up | ok | 2.3 s | card 440x688, scrolls 26px, inputs 44px/16px, smallest tap 30px ("Settings") ([33](33-vdesktop-desktop-verify.jpg)) |
| 20 | desktop: signed in, the realm card, the create card and the hero list | ok | 3.5 s | realm: card 720x267, fits, smallest tap 22px ("Sign out"); create: card 540x688, scrolls 291px, inputs 44px/16px, smallest tap 28px ("Classic"); heroes: card 540x300, fits, smallest tap 22px ("Switch realm") ([34](34-vdesktop-desktop-realm.jpg) [35](35-vdesktop-desktop-create.jpg) [36](36-vdesktop-desktop-heroes.jpg)) |
| 21 | Every card: inside the window, no sideways scroll, 16px inputs, 40px taps, no scroll | ok | 0.0 s | 36 cards measured |

## Notes

- Sizes:

| size | screen | layout |
| --- | --- | --- |
| 844x390 | sign in | card 760x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 844x390 | create (username) | card 760x345, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 844x390 | create (email) | card 760x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 844x390 | code | card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 844x390 | forgot | card 760x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 844x390 | verify | card 760x249, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 844x390 | realm | card 720x236, fits, smallest tap 44px ("Settings") |
| 844x390 | create | card 540x374, fits, inputs 40px/16px, smallest tap 40px ("Settings") |
| 844x390 | heroes | card 540x242, fits, smallest tap 44px ("Settings") |
| 667x375 | sign in | card 627x324, fits, inputs 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 667x375 | create (username) | card 627x359, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 667x375 | create (email) | card 627x324, fits, inputs 40px/16px 40px/16px 40px/16px, smallest tap 40px ("Sign in") |
| 667x375 | code | card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 667x375 | forgot | card 627x236, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 667x375 | verify | card 627x286, fits, inputs 40px/16px, smallest tap 40px ("INPUT") |
| 667x375 | realm | card 627x236, fits, smallest tap 44px ("Settings") |
| 667x375 | create | card 427x359, fits, inputs 40px/16px, smallest tap 40px ("Settings") |
| 667x375 | heroes | card 427x242, fits, smallest tap 44px ("Settings") |
| 390x844 | sign in | card 350x526, fits, inputs 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 390x844 | create (username) | card 350x660, fits, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 390x844 | create (email) | card 350x578, fits, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 390x844 | code | card 350x433, fits, inputs 44px/16px, smallest tap 40px ("Back to sign in") |
| 390x844 | forgot | card 350x523, fits, inputs 44px/16px, smallest tap 40px ("Back to sign in") |
| 390x844 | verify | card 350x501, fits, inputs 44px/16px, smallest tap 40px ("Back to sign in") |
| 390x844 | realm | card 350x236, fits, smallest tap 44px ("Settings") |
| 390x844 | create | card 358x574, fits, inputs 40px/16px, smallest tap 40px ("Settings") |
| 390x844 | heroes | card 374x242, fits, smallest tap 44px ("Settings") |
| desktop | sign in | card 440x650, fits, inputs 44px/16px 44px/16px, smallest tap 30px ("Settings") |
| desktop | create (username) | card 440x688, scrolls 201px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") |
| desktop | create (email) | card 440x688, scrolls 115px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") |
| desktop | code | card 440x556, fits, inputs 44px/16px, smallest tap 30px ("Settings") |
| desktop | forgot | card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") |
| desktop | verify | card 440x688, scrolls 26px, inputs 44px/16px, smallest tap 30px ("Settings") |
| desktop | realm | card 720x267, fits, smallest tap 22px ("Sign out") |
| desktop | create | card 540x688, scrolls 291px, inputs 44px/16px, smallest tap 28px ("Classic") |
| desktop | heroes | card 540x300, fits, smallest tap 22px ("Switch realm") |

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

![19-v390x844-390x844-signin.jpg](19-v390x844-390x844-signin.jpg)

![20-v390x844-390x844-create-username.jpg](20-v390x844-390x844-create-username.jpg)

![21-v390x844-390x844-create-email.jpg](21-v390x844-390x844-create-email.jpg)

![22-v390x844-390x844-code.jpg](22-v390x844-390x844-code.jpg)

![23-v390x844-390x844-forgot.jpg](23-v390x844-390x844-forgot.jpg)

![24-v390x844-390x844-verify.jpg](24-v390x844-390x844-verify.jpg)

![25-v390x844-390x844-realm.jpg](25-v390x844-390x844-realm.jpg)

![26-v390x844-390x844-create.jpg](26-v390x844-390x844-create.jpg)

![27-v390x844-390x844-heroes.jpg](27-v390x844-390x844-heroes.jpg)

![28-vdesktop-desktop-signin.jpg](28-vdesktop-desktop-signin.jpg)

![29-vdesktop-desktop-create-username.jpg](29-vdesktop-desktop-create-username.jpg)

![30-vdesktop-desktop-create-email.jpg](30-vdesktop-desktop-create-email.jpg)

![31-vdesktop-desktop-code.jpg](31-vdesktop-desktop-code.jpg)

![32-vdesktop-desktop-forgot.jpg](32-vdesktop-desktop-forgot.jpg)

![33-vdesktop-desktop-verify.jpg](33-vdesktop-desktop-verify.jpg)

![34-vdesktop-desktop-realm.jpg](34-vdesktop-desktop-realm.jpg)

![35-vdesktop-desktop-create.jpg](35-vdesktop-desktop-create.jpg)

![36-vdesktop-desktop-heroes.jpg](36-vdesktop-desktop-heroes.jpg)


Ports: web 61949, api 61946, game 61947.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.0 s |  |
| stack start-up | 7.1 s |  |
| &nbsp;&nbsp;- browser start | 0.6 s |  |
| &nbsp;&nbsp;- cargo build | 0.9 s |  |
| &nbsp;&nbsp;- containers | 1.5 s |  |
| &nbsp;&nbsp;- web build | 3.6 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.1 s |  |
| &nbsp;&nbsp;- api start | 2.2 s |  |
| &nbsp;&nbsp;- game start | 2.5 s |  |
| teardown | 0.7 s |  |
| **total** | **41.8 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| flow | 33.8 s |  |
| **total** | **34.6 s** | |

