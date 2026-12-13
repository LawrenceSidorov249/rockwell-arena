<h1 align="center">Rockwell Arena - Discrete-Event Simulation Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Rockwell Arena - discrete-event simulation, process modeling, throughput analysis, 3D animation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Rockwell Arena on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://lawrencesidorov249.github.io/rockwell-arena/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Rockwell Arena

Rockwell Arena is a discrete-event simulation environment from Rockwell Automation for modeling manufacturing and logistics processes on Windows desktop. Analysts build flowcharts of process logic, animate them in 3D, and analyze throughput and utilization through simulation runs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 compatible, 1 GB VRAM | Dedicated GPU, 4 GB VRAM for 3D animation |
| Storage | 10 GB free space | 20 GB SSD |
| Arena version | Arena 16.0 | Arena 16.2 or later |

## Recipes

### Recipe 1: Build a basic single-queue model

Model a one-server queue to test flow logic before adding detail.
​
1. Open Arena and drag a Create module onto the flowchart, then double-click it to set time between arrivals.
2. Connect a Process module, set Action to Seize Delay Release, and add a resource with capacity 1.
3. Connect a Dispose module to end the route, then click Run and choose Go.
4. Open the Category Overview report to read average waiting time and utilization.

**Gotcha:** Leaving the Create module's time between arrivals at a constant value gives unrealistic queues; set an exponential distribution instead.

### Recipe 2: Animate operators and stations in 3D

Attach 3D shapes and paths so viewers can watch material flow.

1. Open the 3D view via View > 3D and confirm the model has a defined station layout.
2. Use the 3D editor to place worker and machine graphics at each module's coordinates.
3. Draw a path between stations and assign it to the corresponding Route or Transport logic.
4. Run the simulation and toggle animation speed to check worker movement against the logic.

**Gotcha:** Animations do not affect simulation results; a graphic moving smoothly does not mean the underlying process timing is correct.

### Recipe 3: Set up a resource schedule for shift changes

Give a resource realistic availability windows instead of 24/7 capacity.

1. Open the resource in the Basic Process panel and click the Schedule button.
2. Select Schedule type as Capacity and open the resource schedule editor.
3. Add shift intervals with Capacity values, then set down-time periods for breaks and maintenance.
4. Run a longer replication and compare the utilization report against the shift plan.

**Gotcha:** Schedule intervals must cover the full simulation horizon; gaps default to zero capacity and silently halt the resource.

### Recipe 4: Run a batch of replications for confidence intervals

Move from a single run to statistically meaningful output.

1. Open Setup > Replication Parameters from the Run menu.
2. Set Number of Replications to at least 10 and choose a warm-up period if the system has a transient phase.
3. Select the output statistics of interest in the Reports tab, then run the batch.
4. Read the half-width values in the summary report to judge result precision.

**Gotcha:** Without a warm-up period, initial empty-and-idle conditions bias early statistics and widen confidence intervals.

### Recipe 5: Import a process flow from Visio or a CAD layout

Reuse an existing layout instead of redrawing geometry.

1. Export the layout from your CAD or Visio source as a DXF or image file.
2. In Arena, open View > Background and load the file as a model backdrop.
3. Scale the backdrop against a known dimension, then align module coordinates to the drawing.
4. Lock the background layer and route connectors to match the physical layout.

**Gotcha:** Backdrops are visual only and do not snap modules automatically; misaligned coordinates make 3D animation drift from the logical flow.
​
### Recipe 6: Export results and share a read-only model

Hand off the model and its outputs to someone without Arena.

1. Run the simulation, then use Reports > Save As to export the summary to a spreadsheet or text format.
2. Open File > Save As and choose the packaged model format for distribution.
3. Embed the exported report and 3D screenshots in a shared document.
4. Confirm the recipient can open the package in the free viewer or a licensed install.

**Gotcha:** Opening a packaged model in the viewer does not allow editing or reruns; keep the editable .doe file under version control separately.

## FAQ

### How do I change the units or time base for a model?

Open Setup > Model Parameters from the Run menu and set the base time unit and any conversion factors before adding modules; changing them mid-build reinterprets existing time values.

### Why does my Process module show zero utilization after a long run?

Check whether the resource is defined in the Basic Process panel, whether the process action is set to Seize Delay Release, and whether a schedule has left the resource at zero capacity.
​
### Can I connect Arena output to Excel automatically?

Use the Reports menu to export summary data, or configure a ReadWrite module to push values to a named Excel range during each replication.

### Does the 3D animation require the same machine that runs the batch?

No, animation runs on the desktop used for the session, but a run with 3D enabled consumes more GPU memory, so use a machine with a dedicated GPU for long animated replications.

## Notes
​
Rockwell Arena is a product of Rockwell Automation. Windows, Visio, and Excel are trademarks of their respective owners. Feature availability and dialog names may differ between Arena releases, so confirm menu paths against the version installed.

<!-- m:24c0338c03 -->
