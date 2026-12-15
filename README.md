<h1 align="center">Autodesk BIM Collaborate Pro - Cloud Model Coordination on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Autodesk BIM Collaborate Pro - cloud model coordination, issue management, design collaboration, Revit worksharing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Autodesk BIM Collaborate Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 One-Click Setup</h2>

<p align="center">
  <a href="https://huseyinthompson.github.io/autodesk-bim-collaborate-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added cross-discipline clash grouping in the Coordination space so issues from linked Revit and IFC models can be merged into a single change order.
* Fixed the Models tool dropping sheet-level markups when a model was re-uploaded from Desktop Connector.
* Improved synchronization speed for Workshared Revit models by 40 percent on projects above 500 MB, reducing queue wait in the Publish log.
* Updated the issue export to BCF 3.0, including viewpoints, comments, and assigned-to metadata for Navisworks and Solibri round trips.
* Removed the legacy shared-view folder migration prompt from the Project Admin, alongside the deprecated BIM 360 Team connector.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-09 | BCF 3.0 export, clash grouping, faster publish queue |
| 2026.2 | 2025-11-18 | Desktop Connector v17 support, issue filter presets |
| 2026.1.2 | 2025-10-02 | Sheet markup fix, Revit 2026.2 compatibility, license token fix |
| 2025.4.1 | 2025-08-21 | Custom issue statuses, model compare performance |
| 2025.4 | 2025-07-30 | Shortcut navigation, role-based approval workflows |
​
## Core features

* Coordinate multi-discipline models in a shared cloud space with automatic clash detection.
* Assign, track, and close issues from Revit, Navisworks, or a web browser, with BCF import and export.
* Host Workshared Revit models in the cloud through Desktop Connector without local servers.
* Review design options and change sets in a shared Design Collaboration timeline with version history.
* Compare two versions of a model or sheet and highlight geometry and property changes.
* Set role-based permissions and approval gates for each discipline in Project Admin.
* Publish sheets and models to the project automatically from Revit on a schedule.
* View and comment on Revit, IFC, DWG, and PDF files with per-viewpoint markup.
​
## Migration from previous versions

The 2026 release retires the legacy BIM 360 Team connector and moves the shared-view folder into the Design Collaboration timeline, so existing shared views must be re-imported from the archived folder. Custom issue statuses are now stored at the project level rather than per user profile, which means older per-user status lists are not carried over automatically.

Before upgrading, export project issue templates and status lists from the old version, and back up the local Desktop Connector cache folder, then run the new installer from the Autodesk Access or the BIM Collaborate Pro MSI, and re-import the exported configuration from Projects Tool in your BIM project administration page after sign-in.

## FAQ

### Does issue assignment in BIM Collaborate Pro sync back to Revit?

Yes, issues assigned to a Revit user appear in the Revit add-in panel, and any status change made there syncs to the cloud project on the next refresh.
​
### What is the difference between Design Collaboration and Coordination spaces?

Design Collaboration hosts team-hosted workshared models and change sets, while Coordination hosts linked models and clash results for multi-discipline review.
​
### Can I downgrade a coordinated model back to a local Workshared setup?

Yes, you can detach a hosted model from Revit, back up the project admin settings, and re-open it with a local central file.

### Does BIM Collaborate Pro support IFC or DWG models from RFA or Navisworks?

IFC and DWG models can be uploaded and viewed directly, and Navisworks can publish NWC files to the Coordination space as reference models.

## Notes

Autodesk, Revit, BIM Collaborate Pro, Navisworks, Solibri, and IFC are trademarks or registered trademarks of their respective owners. Autodesk BIM Collaborate Pro is not affiliated with, endorsed by, or sponsored by any other vendor.

<!-- m:5fe2e0a1f2 -->
