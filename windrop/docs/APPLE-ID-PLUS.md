# Apple ID Plus

Apple ID Plus is Windrop's built-in account plugin for signing in to an Apple ID on Windows, obtaining an AirDrop identity, and syncing contacts. It reuses the existing Apple ID settings page, and when Apple requires verification you can use a physical security key (FIDO) through the Windows security dialog; regular accounts can still use a device verification code or an SMS verification code.

## Installation and sign-in

1. Open **Settings → Plugins → Accounts**, select the built-in **Apple ID Plus**, and apply the changes. The installation will ask you to confirm adding the bundled Apple Root CA to **this PC's trusted root certificate store**, so that WebView2 can verify the sign-in connection. This trust setting applies to all users on the computer; when the plugin is removed, the installer only revokes the certificates it added itself and has recorded.
2. Open **Settings → Accounts**, enable **Apple ID Plus** in the Apple ID settings, then select **Sign in to Apple ID…**. Installing the plugin itself does not switch the sign-in method.
3. After signing in, wait for the AirDrop identity to be ready. The identity includes an Apple-issued certificate and a validation record; if Apple temporarily does not issue the token, Windrop keeps trying in later refreshes. Once the identity is ready, you can select **Contacts Only** in the receiving settings.

Accounts with iCloud Advanced Data Protection (ADP) enabled can also try using Plus. Sign-in and identity issuance still depend on Apple's verification result for the account.

## Contacts and sign-in options

| Option | What it does |
| --- | --- |
| **Use an app-specific password to read contacts** | Save an app-specific password in the Apple ID settings, then click **Refresh identity** to sync iCloud contacts. This mode uses CardDAV instead of the contacts token obtained during sign-in. A failed sync keeps the old contacts. The password is protected by DPAPI for the current Windows user; with TPM enabled, it is protected by the TPM together with the account. |
| **Disable request-header fallback** | When there are no custom request headers, this pins the iCloud 15.11 configuration, making it easier to troubleshoot issues caused by automatic configuration switching. Network retries within the same configuration, as well as SMS, device verification code, and security key verification, proceed as usual. Leave this at its default in most cases. |

If you don't use iCloud sync, you can also import `.vcf` contacts on the Apple ID page. For more about AirDrop identities, contact modes, and importing, see [AirDrop "Contacts Only"](wiki/Apple-ID-Contacts-Only.md).

## Protect this account with TPM

**Enable TPM protection** is an optional feature offered by the Windows GPUI client that supports it. It is off by default and requires an available TPM 2.0. It binds the sign-in session, AirDrop token, and saved app-specific password to the current Windows user and this computer, and makes AirDrop use a new, non-exportable private key created inside the TPM. It mainly prevents offline copying of credentials; physical security keys are still used according to Apple's sign-in requirements.

- **Already signed in**: Stay signed in and click **Enable TPM protection** in the Apple ID Plus settings. Windrop migrates the available sign-in credentials and contact hashes, and requests a new AirDrop certificate for the new TPM key from Apple. Issuance may take a few minutes; please wait until the migration finishes. On success, the old software private key and old sign-in credentials are cleaned up; if the migration fails, the original identity is kept — if the Apple session has expired, sign in again and retry.
- **First sign-in**: You can enable TPM protection first, then sign in to create a protected AirDrop identity.
- **Switching back to standard mode or removing Plus**: Sign out of the TPM-protected account first. While protection is active, the Plus switch stays on, because the identity's sign-in and renewal depend on Plus. After signing out you can turn off Plus and sign in again using the standard method. Sign out before importing an identity from a Mac as well.
- **Changing computers, resetting the TPM, or reinstalling the system**: If the original credentials cannot be unsealed, sign in again in the new environment. Copying the old credentials directory cannot substitute for signing in again.

## Frequently asked questions

- **Signed in successfully but no AirDrop identity yet**: After waiting a while, click **Refresh identity** and check whether the certificate and validation record are ready.
- **Contact sync failed**: Make sure the app-specific password belongs to the current account, then try **Refresh identity** again. If you are using the sign-in token and the contacts permission was not obtained during sign-in, signing in again will request it once more.
- **Encountering `-22410`**: This is an error from Apple's sign-in stage and may be related to the local Apple device registration information. First see the [troubleshooting guide](SUPPORT.md), then check the ADI as instructed.
- **TPM migration failed**: Keep the original account and record the error message first. The migration log is at `%LOCALAPPDATA%\Windrop\appleid-tpm-migration.log`; when reporting, only share the redacted failed stage and error code.
