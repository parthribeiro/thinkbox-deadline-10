<h1 align="center">Thinkbox Deadline 10 - Render Farm Management and Job Scheduling for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Thinkbox Deadline 10 - render farm management, job scheduler, remote render monitoring, VFX pipeline</i></p>

<p align="center"><img src="./assets/cover.png" alt="Thinkbox Deadline 10 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Windows Install Guide</h2>
​
<p align="center">
  <a href="https://parthribeiro.github.io/thinkbox-deadline-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added the Remote Connection panel in Monitor, so workers on remote subnets can be inspected and restarted without editing the AWS or cloud credentials file manually.
* Fixed a rendering stall in the 3ds Max 2027 submitter where jobs with tyCache and V-Ray proxies would sit in the Waiting state after a worker restart.
* Improved the Repository database scheduler so large queues of over 20,000 pending jobs load in Monitor roughly twice as fast.
* Removed the legacy Deadline 9 Relay API endpoints, and the Command Line Executable now exits with code 2 when those flags are supplied.
* Bumped the bundled Python runtime for plugin scripting from 3.9 to 3.11, and updated the Nuke submitter to 15.2.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 10.4.2 | 2026-02-18 | Remote Connection panel, 3ds Max proxy fix, Python 3.11 runtime |
| 10.4.1 | 2026-01-27 | Faster queue loading, Nuke 15.2 submitter, Relay API removal |
| 10.4.0 | 2025-12-09 | Pool based scheduling rewrite, Monitor dark theme, Blender 4.4 |
| 10.3.5 | 2025-11-04 | License failover fix, worker log rotation, C4D 2026 plugin |
| 10.3.4 | 2025-10-14 | Timeout handling in H.264 job, Launcher tray fix, Houdini 20.5 |

## Core features

* Schedule and dispatch render jobs across Windows, Linux and macOS workers from a single Repository.
* Connect to Maya, 3ds Max, Nuke, Houdini, Blender, Cinema 4D and After Effects through per-application submitter plugins.
* Monitor farm activity with the Deadline Monitor application, including per job status, worker load and render time charts.
* Set up pools and groups to route jobs to the machines, licenses or throughput tiers they belong to.
* Run jobs as event plugins and pre or post job scripts to automate frame checks, encoding steps and asset transfers.
* Watch renders remotely through the Remote Connection panel and web service, including live worker log streaming.
* Control the farm from the Command Line Executable, including job submission, worker state changes and quota queries.
* Back up and restore Repository configuration with the Deadline Database Backup tool, including job history and plugin settings.

## Migration from previous versions

Deadline 10 replaces the Deadline 9 Relay API endpoints, and the Command Line Executable no longer accepts the legacy Relay flags. Repository settings that were stored in the old `Repository.ini` layout are migrated automatically on first launch, but custom event plugins and submitter scripts that call the Relay API need to be rewritten against the Deadline 10 scripting interface. Pool based scheduling is now the default and the pool weight fields from Deadline 9 are ignored.

Before upgrading, stop the Deadline Launcher and all worker processes, then back up the entire Repository directory and the `C:\ProgramData\Thinkbox\Deadline10` settings folder. Run the 10.x installer on the Repository machine first, let it migrate the database, then install on each worker. After the Repository restarts, open Monitor and confirm the worker list and pools before resubmitting any jobs.

## FAQ

### Can Deadline 10 manage workers that are offline?

Offline workers keep their last known state in the Repository and appear greyed out in Monitor. When a worker reconnects, any jobs assigned to it during the outage are requeued automatically based on the job's failure handling settings.

### How do I move a job to a different pool after it has been submitted?

Open the job in Monitor, right click and choose Modify Job, then edit the Pool field. Jobs that are already rendering keep their current worker until the next task cycle unless you requeue them first.

### Does Deadline 10 store render output or only the job metadata?

The Repository stores job metadata, tasks, logs and auxiliary files, not rendered frames. Render output stays in the output directory set on the job, so storage planning for frames is handled separately from the database.

### Can I run the Repository and a worker on the same machine?

Yes. The Repository installation can also host a worker, which is common for small studios and test setups. The worker connects to the local Repository through the same launcher workflow as remote workers.

## Notes

Thinkbox Deadline is a product of AWS Thinkbox. Windows, Maya, 3ds Max, Nuke, Houdini, Blender, Cinema 4D and After Effects are trademarks of their respective owners. Version numbers and release dates listed here reflect the Windows build channel.

<!-- m:1f6d10163e -->

