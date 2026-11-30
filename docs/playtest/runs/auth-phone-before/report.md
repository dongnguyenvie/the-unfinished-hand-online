# e2e flow `auth-phone`: FAILED

The sign-in card, the realm, create and hero cards at phone sizes: fit, input size, tap targets.

Run 2026-11-30T02:00:20.541Z, 39 s, by `pnpm e2e auth-phone` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | 844x390: Sign in | ok | card 440x358, scrolls 173px, inputs 44px/16px 44px/16px, smallest tap 36px ("Forgot password?") ([01](01-v844x390-844x390-signin.jpg)) |
| 2 | 844x390: Create account, username and email | ok | username: card 440x358, scrolls 432px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in"); email: card 440x358, scrolls 333px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") ([02](02-v844x390-844x390-create-username.jpg) [03](03-v844x390-844x390-create-email.jpg)) |
| 3 | 844x390: Sign in with a code instead, Forgot password | ok | code: card 440x358, scrolls 79px, inputs 44px/16px, smallest tap 36px ("Back to sign in"); forgot: card 440x358, scrolls 169px, inputs 44px/16px, smallest tap 36px ("Back to sign in") ([04](04-v844x390-844x390-code.jpg) [05](05-v844x390-844x390-forgot.jpg)) |
| 4 | 844x390: the code step after an email sign-up | ok | card 440x358, scrolls 169px, inputs 44px/16px, smallest tap 36px ("Back to sign in") ([06](06-v844x390-844x390-verify.jpg)) |
| 5 | 844x390: signed in, the realm card, the create card and the hero list | ok | realm: card 720x267, fits, smallest tap 22px ("Sign out"); create: card 540x358, scrolls 618px, inputs 41px/18px, smallest tap 28px ("Classic"); heroes: card 540x237, fits, smallest tap 22px ("Switch realm") ([07](07-v844x390-844x390-realm.jpg) [08](08-v844x390-844x390-create.jpg) [09](09-v844x390-844x390-heroes.jpg)) |
| 6 | 667x375: Sign in | ok | card 440x343, scrolls 188px, inputs 44px/16px 44px/16px, smallest tap 36px ("Forgot password?") ([10](10-v667x375-667x375-signin.jpg)) |
| 7 | 667x375: Create account, username and email | ok | username: card 440x343, scrolls 447px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in"); email: card 440x343, scrolls 348px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") ([11](11-v667x375-667x375-create-username.jpg) [12](12-v667x375-667x375-create-email.jpg)) |
| 8 | 667x375: Sign in with a code instead, Forgot password | ok | code: card 440x343, scrolls 94px, inputs 44px/16px, smallest tap 36px ("Back to sign in"); forgot: card 440x343, scrolls 184px, inputs 44px/16px, smallest tap 36px ("Back to sign in") ([13](13-v667x375-667x375-code.jpg) [14](14-v667x375-667x375-forgot.jpg)) |
| 9 | 667x375: the code step after an email sign-up | ok | card 440x343, scrolls 184px, inputs 44px/16px, smallest tap 36px ("Back to sign in") ([15](15-v667x375-667x375-verify.jpg)) |
| 10 | 667x375: signed in, the realm card, the create card and the hero list | ok | realm: card 627x267, fits, smallest tap 22px ("Sign out"); create: card 540x197, scrolls 779px, inputs 41px/18px, smallest tap 28px ("Classic"); heroes: card 540x197, scrolls 40px, smallest tap 22px ("Switch realm") ([16](16-v667x375-667x375-realm.jpg) [17](17-v667x375-667x375-create.jpg) [18](18-v667x375-667x375-heroes.jpg)) |
| 11 | 390x844: Sign in | ok | the rotate hint covers the card: sign-in is played sideways ([19](19-v390x844-390x844-rotate-hint.jpg)) |
| 12 | desktop: Sign in | ok | card 440x650, fits, inputs 44px/16px 44px/16px, smallest tap 30px ("Settings") ([20](20-vdesktop-desktop-signin.jpg)) |
| 13 | desktop: Create account, username and email | ok | username: card 440x688, scrolls 221px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings"); email: card 440x688, scrolls 122px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 30px ("Settings") ([21](21-vdesktop-desktop-create-username.jpg) [22](22-vdesktop-desktop-create-email.jpg)) |
| 14 | desktop: Sign in with a code instead, Forgot password | ok | code: card 440x556, fits, inputs 44px/16px, smallest tap 30px ("Settings"); forgot: card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") ([23](23-vdesktop-desktop-code.jpg) [24](24-vdesktop-desktop-forgot.jpg)) |
| 15 | desktop: the code step after an email sign-up | ok | card 440x646, fits, inputs 44px/16px, smallest tap 30px ("Settings") ([25](25-vdesktop-desktop-verify.jpg)) |
| 16 | desktop: signed in, the realm card, the create card and the hero list | ok | realm: card 720x267, fits, smallest tap 22px ("Sign out"); create: card 540x688, scrolls 288px, inputs 41px/18px, smallest tap 28px ("Classic"); heroes: card 540x237, fits, smallest tap 22px ("Switch realm") ([26](26-vdesktop-desktop-realm.jpg) [27](27-vdesktop-desktop-create.jpg) [28](28-vdesktop-desktop-heroes.jpg)) |
| 17 | Every card: inside the window, no sideways scroll, 16px inputs, 40px taps, no scroll | **FAIL** | assertion failed: 844x390 sign in: a tap target is 36px ("Forgot password?"); 844x390 sign in: the card scrolls 173px; 844x390 create (username): the card scrolls 432px; 844x390 create (email): the card scrolls 333px; 844x390 code: a tap target is 36px ("Back to sign in"); 844x390 code: the card scrolls 79px; 844x390 forgot: a tap target is 36px ("Back to sign in"); 844x390 forgot: the card scrolls 169px; 844x390 verify: a tap target is 36px ("Back to sign in"); 844x390 verify: the card scrolls 169px; 844x390 realm: a tap target is 22px ("Sign out"); 844x390 create: a tap target is 28px ("Classic"); 844x390 heroes: a tap target is 22px ("Switch realm"); 667x375 sign in: a tap target is 36px ("Forgot password?"); 667x375 sign in: the card scrolls 188px; 667x375 create (username): the card scrolls 447px; 667x375 create (email): the card scrolls 348px; 667x375 code: a tap target is 36px ("Back to sign in"); 667x375 code: the card scrolls 94px; 667x375 forgot: a tap target is 36px ("Back to sign in"); 667x375 forgot: the card scrolls 184px; 667x375 verify: a tap target is 36px ("Back to sign in"); 667x375 verify: the card scrolls 184px; 667x375 realm: a tap target is 22px ("Sign out"); 667x375 create: a tap target is 28px ("Classic"); 667x375 heroes: a tap target is 22px ("Switch realm"); 667x375 heroes: the card scrolls 40px |

## Notes

- Sizes:

| size | screen | layout |
| --- | --- | --- |
| 844x390 | sign in | card 440x358, scrolls 173px, inputs 44px/16px 44px/16px, smallest tap 36px ("Forgot password?") |
| 844x390 | create (username) | card 440x358, scrolls 432px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 844x390 | create (email) | card 440x358, scrolls 333px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 844x390 | code | card 440x358, scrolls 79px, inputs 44px/16px, smallest tap 36px ("Back to sign in") |
| 844x390 | forgot | card 440x358, scrolls 169px, inputs 44px/16px, smallest tap 36px ("Back to sign in") |
| 844x390 | verify | card 440x358, scrolls 169px, inputs 44px/16px, smallest tap 36px ("Back to sign in") |
| 844x390 | realm | card 720x267, fits, smallest tap 22px ("Sign out") |
| 844x390 | create | card 540x358, scrolls 618px, inputs 41px/18px, smallest tap 28px ("Classic") |
| 844x390 | heroes | card 540x237, fits, smallest tap 22px ("Switch realm") |
| 667x375 | sign in | card 440x343, scrolls 188px, inputs 44px/16px 44px/16px, smallest tap 36px ("Forgot password?") |
| 667x375 | create (username) | card 440x343, scrolls 447px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 667x375 | create (email) | card 440x343, scrolls 348px, inputs 44px/16px 44px/16px 44px/16px, smallest tap 40px ("Sign in") |
| 667x375 | code | card 440x343, scrolls 94px, inputs 44px/16px, smallest tap 36px ("Back to sign in") |
| 667x375 | forgot | card 440x343, scrolls 184px, inputs 44px/16px, smallest tap 36px ("Back to sign in") |
| 667x375 | verify | card 440x343, scrolls 184px, inputs 44px/16px, smallest tap 36px ("Back to sign in") |
| 667x375 | realm | card 627x267, fits, smallest tap 22px ("Sign out") |
| 667x375 | create | card 540x197, scrolls 779px, inputs 41px/18px, smallest tap 28px ("Classic") |
| 667x375 | heroes | card 540x197, scrolls 40px, smallest tap 22px ("Switch realm") |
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

## Log tail: api

```
[2m2026-11-30T02:00:58.153527Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/mmo/character-names/{name}, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 8.412332999999999, [1;32mrequest_id[0m[32m: 01a22a2f-1421-7498-8b11-7bf19966f3ec, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.171429Z[0m [32m INFO[0m [1;32mrb_mod_characters::app::create[0m[32m: [32mcharacter_created, [1;32mcharacter_id[0m[32m: 01a22a2f-142d-745f-93b7-9510c7e63760, [1;32mclass[0m[32m: "warden"[0m
    [2;3mat[0m crates/modules/characters/src/app/create.rs:123

  [2m2026-11-30T02:00:58.174321Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /v1/mmo/characters, [1;32mstatus[0m[32m: 201, [1;32mduration_ms[0m[32m: 18.901958, [1;32mrequest_id[0m[32m: 01a22a2f-142b-7787-bcc6-07a8d0e4bd32, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.176138Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: OPTIONS, [1;32mpath[0m[32m: /v1/mmo/enter, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 0.021875, [1;32mrequest_id[0m[32m: 01a22a2f-1440-70a1-b7a0-e264c2f758ce, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.205300Z[0m [32m INFO[0m [1;32mrb_mod_zones::app::enter[0m[32m: [32mzone enter, [1;32mcharacter[0m[32m: 01a22a2f-142d-745f-93b7-9510c7e63760, [1;32minstance[0m[32m: 01a22a2e-9f6e-7451-9495-0e19e89335b5, [1;32mzone[0m[32m: ow:0:0, [1;32mchannel[0m[32m: 1, [1;32mepoch[0m[32m: 1[0m
    [2;3mat[0m crates/modules/zones/src/app/enter.rs:128

  [2m2026-11-30T02:00:58.205480Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /v1/mmo/enter, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 28.782667, [1;32mrequest_id[0m[32m: 01a22a2f-1440-70a1-b7a0-e26571a3bfb3, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.207105Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: OPTIONS, [1;32mpath[0m[32m: /v1/mmo/characters/{id}/social, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 0.019125, [1;32mrequest_id[0m[32m: 01a22a2f-145f-777d-9147-c0764bb4a84f, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.209768Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: OPTIONS, [1;32mpath[0m[32m: /v1/mmo/characters/{id}/chat-history, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 0.018958, [1;32mrequest_id[0m[32m: 01a22a2f-1461-7067-bb64-6a0781a26c36, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.220602Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/mmo/characters/{id}/chat-history, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 9.938666000000001, [1;32mrequest_id[0m[32m: 01a22a2f-1462-7783-8adc-30b71f0ed0de, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.226134Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/mmo/characters/{id}/social, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 18.517791, [1;32mrequest_id[0m[32m: 01a22a2f-145f-777d-9147-c07766a63e55, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.390121Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/me, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 6.26125, [1;32mrequest_id[0m[32m: 01a22a2f-150f-714f-8bfd-459e636d6dab, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.407855Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/mmo/characters, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 14.329915999999999, [1;32mrequest_id[0m[32m: 01a22a2f-1519-72b2-a6d8-ca67b04d89fc, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T02:00:58.413814Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/mmo/seasons/current, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 3.892375, [1;32mrequest_id[0m[32m: 01a22a2f-1529-74fd-b3e3-8db99ff831f7, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61
```

## Log tail: game

```
[2m2026-11-30T02:00:17.753183Z[0m [33m WARN[0m [1;33mrb_game_app[0m[33m: [33mDEBUG_TOOLS=1: the debug kit is ON (debug ops accepted on mmo:gm:*)[0m
    [2;3mat[0m crates/game/app/src/lib.rs:96

  [2m2026-11-30T02:00:17.768592Z[0m [32m INFO[0m [1;32mrb_game_app[0m[32m: [32mcontent loaded, [1;32mhash[0m[32m: 6319048779641856487, [1;32mpath[0m[32m: /Users/nolan/orca/workspaces/brushwild-online/phone-login/content/gen/content.bin[0m
    [2;3mat[0m crates/game/app/src/lib.rs:56

  [2m2026-11-30T02:00:17.774341Z[0m [32m INFO[0m [1;32mrb_bin_game[0m[32m: [32mgame node starting, [1;32mserver_id[0m[32m: dev-1, [1;32mshards[0m[32m: 6, [1;32mio[0m[32m: 2, [1;32mside[0m[32m: 1[0m
    [2;3mat[0m crates/bins/game/src/main.rs:85

  [2m2026-11-30T02:00:17.780961Z[0m [32m INFO[0m [1;32mrb_game_host[0m[32m: [32madmin listening, [1;32maddr[0m[32m: 127.0.0.1:63746[0m
    [2;3mat[0m crates/game/host/src/lib.rs:193

  [2m2026-11-30T02:00:17.781037Z[0m [32m INFO[0m [1;32mrb_game_host[0m[32m: [32mgame listening, [1;32maddr[0m[32m: 127.0.0.1:63745, [1;32mserver_id[0m[32m: dev-1[0m
    [2;3mat[0m crates/game/host/src/lib.rs:203

  [2m2026-11-30T02:00:33.741797Z[0m [32m INFO[0m [1;32mrb_game_host::zone::effects[0m[32m: [32mzone room started, [1;32mshard[0m[32m: 0, [1;32minstance[0m[32m: [1, 162, 42, 46, 159, 110, 116, 81, 148, 149, 14, 25, 232, 147, 53, 181][0m
    [2;3mat[0m crates/game/host/src/zone/effects.rs:40
```


Ports: web 63747, api 63744, game 63745.

