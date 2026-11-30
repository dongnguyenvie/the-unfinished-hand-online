# e2e flow `auth`: passed

Sign up and sign in both ways through the pencil card: username + password, email + password, codes; the hero preview.

Run 2026-11-30T09:30:22.084Z, 118 s, by `pnpm e2e auth` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone opens the title signed out: the card has Sign in and Create account | ok | identifier + password, "Forgot password?" and "Sign in with a code instead" ([01](01-phone-signin.jpg)) |
| 2 | Create account with a username: the no-recovery warning, then signed in | ok | e2e_tywct: "Admin" is reserved, the new account lands on the realm card ([02](02-phone-create-username.jpg) [03](03-phone-realm.jpg)) |
| 3 | The account panel shows the username, no email and the password | ok | e2e_tywct · Not added · password Set ([04](04-phone-account.jpg)) |
| 4 | Sign out; a wrong password is refused; the username signs back in | ok | "Wrong username, email or password.", then E2E_TYWCT (any case) signs in ([05](05-phone-wrong-password.jpg)) |
| 5 | Create account with an email: the code confirms it, then signed in | ok | e2e-tywct-b@example.test ([06](06-desktop-verify.jpg)) |
| 6 | Sign out; the email and password sign in | ok | no code needed after the first |
| 7 | The username account adds an email in the account panel | ok | e2e_tywct can now recover through e2e-tywct-a@example.test ([07](07-phone-account-email.jpg)) |
| 8 | Sign in with a code instead (a new account), then add a password and use it | ok | e2e-tywct-c@example.test: code sign-in, password added, password sign-in ([08](08-phone-account-password.jpg)) |
| 9 | Forgot password: a code to the email, a new password, the old one refused | ok | the reset signs in; the old password no longer works ([09](09-desktop-reset.jpg)) |
| 10 | Desktop: the create card has the hero preview beside it, one per class | ok | Warden, Emberwright, Tamer with their names on the plate, then turned by a drag ([10](10-desktop-preview-warden.jpg) [11](11-desktop-preview-emberwright.jpg) [12](12-desktop-preview-tamer.jpg) [13](13-desktop-preview-dragged.jpg)) |
| 11 | Phone: the hero preview sits above the create card | ok | Warden, Emberwright, Tamer with their names on the plate, then turned by a drag ([14](14-phone-preview-warden.jpg) [15](15-phone-preview-emberwright.jpg) [16](16-phone-preview-tamer.jpg) [17](17-phone-preview-dragged.jpg)) |

## Notes

- Browser errors (first 3): phone: console: Failed to load resource: the server responded with a status of 400 (Bad Request) | phone: console: Failed to load resource: the server responded with a status of 401 (Unauthorized) | desktop: console: Failed to load resource: the server responded with a status of 401 (Unauthorized)

## Screenshots

![01-phone-signin.jpg](01-phone-signin.jpg)

![02-phone-create-username.jpg](02-phone-create-username.jpg)

![03-phone-realm.jpg](03-phone-realm.jpg)

![04-phone-account.jpg](04-phone-account.jpg)

![05-phone-wrong-password.jpg](05-phone-wrong-password.jpg)

![06-desktop-verify.jpg](06-desktop-verify.jpg)

![07-phone-account-email.jpg](07-phone-account-email.jpg)

![08-phone-account-password.jpg](08-phone-account-password.jpg)

![09-desktop-reset.jpg](09-desktop-reset.jpg)

![10-desktop-preview-warden.jpg](10-desktop-preview-warden.jpg)

![11-desktop-preview-emberwright.jpg](11-desktop-preview-emberwright.jpg)

![12-desktop-preview-tamer.jpg](12-desktop-preview-tamer.jpg)

![13-desktop-preview-dragged.jpg](13-desktop-preview-dragged.jpg)

![14-phone-preview-warden.jpg](14-phone-preview-warden.jpg)

![15-phone-preview-emberwright.jpg](15-phone-preview-emberwright.jpg)

![16-phone-preview-tamer.jpg](16-phone-preview-tamer.jpg)

![17-phone-preview-dragged.jpg](17-phone-preview-dragged.jpg)


Ports: web 60941, api 60938, game 60939.

