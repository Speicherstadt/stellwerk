---
title: "Sync an Android phone with Syncthing-Fork"
description: >-
  Add an Android phone with Syncthing-Fork and a QR code, back up its camera photos to your server
  and learn what Stellwerk can't control on a phone.
---

# Adding an Android phone

A phone runs no Stellwerk agent. It uses the free app **Syncthing-Fork**, and Stellwerk sets up the server side. On the phone you do a few taps once. **iPhone and iPad are not supported.**

Get the app from [F-Droid](https://f-droid.org/packages/com.github.catfriend1.syncthingfork) or [GitHub](https://github.com/researchxxl/syncthing-android/releases/latest). Syncthing lists it among the [Android apps](https://docs.syncthing.net/users/contrib.html); the former official app is discontinued.

## Pair the phone { #android-phone }

1. Install Syncthing-Fork and open it once.
2. In Stellwerk, click **Pair device → Android phone**. The dialog shows a QR code with the server's device ID and the server's address.
3. In the app, tap **Devices → +**, then the QR icon, and scan the code.
4. Under **Addresses**, enter the address from the dialog, such as `tcp://sync.example.org:22001`. Tap the check mark (**Add**). The server doesn't announce itself.
5. The phone shows up in the dialog, under **Devices → Waiting devices** and under **Needs you**.
6. Compare the device ID with the app's (menu → **Show device ID**; the first two blocks are bold). Then **Accept**.

Instead of waiting for the phone, you can paste its device ID into the dialog.

??? note "A phone you rejected keeps showing up"

    **Reject** forgets the request, but a phone that keeps trying shows up again. Delete the server in the app too: open it under **Devices**, then **Delete Device**.

## Choose folders and back up the camera { #android-folders }

!!! warning "Send only also sends deletions"

    A photo you delete on the phone to free space goes from the server too. It stays only in the server's versions, one year by default.

1. Pick the folders in the dialog. **Back up the camera** is checked: a new folder *Camera &lt;name&gt;* that the phone only sends and the server keeps with versions.
2. In the app, each folder arrives as an **invitation** (“Device … wants to share folder …”). Tap **Accept**.
3. Pick the folder on the phone, for the camera `DCIM/Camera`.
4. Set the **folder type** the dialog names, such as *Send Only*.

Existing folders go to the phone as Both. If a camera folder of that name exists, for example from before you removed the phone, the new one gets a number.

## What you see of a phone { #android-status }

- **List and page:** it is listed as **Android · Syncthing-Fork · no agent**. Its page names the folder type to set, instead of a path.
- **Matrix:** it gets folders like any device; a new one is again an invitation to accept in the app.
- **Progress:** card and folder page show **Invitation open**, the matrix **invited**, until the phone takes the folder, then its progress, from the server's view.
- **Online and last seen** come from the server's connection to the phone.

**Remove** also removes the phone from the server; delete the server in the app as well.

## Settings in the app { #android-settings }

- **Wi-Fi or charging only:** **Settings → Run conditions**.
- **Auto Accept** on the server device accepts invitations on its own, but uses a default place and type, usually Send & Receive. Leave it off for the camera.

## What Stellwerk can't do on a phone { #android-limits }

- It can't choose the folder on the phone, set its folder type, browse it, revert its changes or update the app.
- The matrix mode only says which folder type to set; Stellwerk doesn't see the one the phone uses.
- If the phone uses another type, the server still takes what it sends. The server's versions keep what was overwritten.
- [Files that are not in sync](conflicts.md#why-not-100) has only the server's view.

**iPhone and iPad:** Syncthing has no official app for iOS. The iOS apps on Syncthing's [list of community apps](https://docs.syncthing.net/users/contrib.html), such as Synctrain, come from third parties; Stellwerk doesn't test or support them.
