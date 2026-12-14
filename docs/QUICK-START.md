# Syncoba in a few minutes

**Design preview.** The prototype uses sample folders and simulated transfers. Download [Syncoba.html](../prototype/Syncoba.html) with GitHub’s **Download raw file** button. Open the saved file in a browser. You can explore the app without connecting an account.

## Try a backup

1. On Home, choose **Back up** under “I want to”.
2. Choose a sample source and destination. Use **Add destination** to include a second location.
3. Select **Ready** to review the example checks. Open **Options** to try content verification.
4. Select **Start backup**. In Activity, pause one destination. Watch the other continue. Resume when ready.
5. Open **History → Export CSV** after the run. The sample spreadsheet has one row per source–destination mapping. Open it in Excel or choose **File → Import → Upload** in Google Sheets.

## Which operation should I choose?

| I want to… | Choose | What to expect |
|---|---|---|
| Make a one-time duplicate | Copy | Originals stay where they are. |
| Keep copies as files change | Back up | Deleting an original leaves its backup available. |
| Free space after a verified transfer | Move | Originals can be removed. Review the locations carefully. |
| Work in both folders | Sync | Changes and deletions can travel both ways. |
| Make one folder match another | Mirror | Files found only at the destination may be removed. |
| See what differs | Compare | Lists differences without changing files. |
| Check that copies match | Verify | Checks contents without changing files. |

## Read the animation

Each grid shows the data selected for this job. In Copy and Back up, the source stays full. In Move, the source falls as verified files leave it. A paused destination keeps its progress. Use the percentage and status beside each grid if you prefer to skip the animation.

## Try recovering a connection

Select **Simulate disconnect** on one active destination. The other destination continues. Select **Reconnect** and confirm the interrupted percentage advances again. For other conditions, look up the message code in the [error guide](ERROR-CATALOG.md).

The preview resets on reload. Only the CSV export creates a download. The [walkthrough](PROTOTYPE.md) lists the simulated features and limitations.

## Change the appearance

Choose **Settings → Appearance**. Select Regular Light, Regular Dark, Terminal White or Terminal Dark. The sample changes immediately. Choose **Done** to return to your work.

## Try several locations

Choose Copy, Move or Sync. Use **Add source** to bring several folders to one computer or **Add destination** to reach several locations from one folder. Remove extra locations on one side to switch layouts. Sync is bidirectional.

To preview Move, inspect the source and destination paths, type **MOVE** exactly and select **Confirm move**. Cancel if any location is wrong. The prototype uses sample data.
