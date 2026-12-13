<h1 align="center">Dassault Catia - Mechanical Design and Simulation Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-f59e0b?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Dassault Catia - part design, surfacing, assembly modeling, drafting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Dassault Catia on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Grab the Installer</h2>

<p align="center">
  <a href="https://andreevpallavi2003.github.io/dassault-catia/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Dassault Catia

Dassault Catia is a computer-aided design and engineering application from Dassault Systemes for modeling mechanical parts and assemblies, building surfacing geometry, and producing simulation and drafting output on Windows workstations.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1909 or later) | Windows 11 64-bit |
| CPU | 4-core x86-64, 2.5 GHz | 8-core x86-64, 3.5 GHz or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | Discrete GPU, 2 GB VRAM, OpenGL 4.5 | Certified workstation GPU, 8 GB VRAM |
| Storage | 30 GB free on SSD | 100 GB free NVMe SSD |
| Display | 1920x1080 | 2560x1440 or dual monitors |

## Recipes

### Recipe 1: Create a parametric part from a sketch

Build a solid from a 2D profile with dimensions you can drive later.

1. Open Start > Mechanical Design > Part Design, then pick a reference plane in the tree.
2. Select Sketch, draw a closed profile, and apply dimensional constraints.
3. Exit the sketch and choose Pad, entering a length in the dialog.
4. Edit a sketch constraint value and confirm the pad updates.
5. Save as a CATPart file.

**Gotcha:** An unconstrained sketch still pads, but later edits can flip geometry; check the degrees-of-freedom indicator before exiting.

### Recipe 2: Assemble components with constraints

Place multiple parts into a product and lock their relative positions.

1. Start an Assembly design from the New dialog and insert existing CATPart files.
2. Select Fix on the first component to anchor it.
3. Use Coincidence or Contact constraint to align mating planar faces.
4. Add an Offset constraint for the required clearance, then update.

**Gotcha:** Conflicting constraints throw an over-constrained error; remove the offending constraint instead of forcing the assembly update.

### Recipe 3: Build a lofted surface over section curves

Create a smooth surface passing through several ordered cross-sections.

1. In Generative Shape Design, sketch each section curve on parallel planes.
2. Select the Loft command and pick the sections in order.
3. Set the spine and any guide curves, then preview the surface.
4. Adjust continuity settings and confirm.

**Gotcha:** Sections must share a consistent direction and seam; mismatched seam points produce a twisted surface that looks correct in the preview only until you rotate.
​
### Recipe 4: Run a static stress analysis on a part
​
Check deflection and stress under a load before committing to a design.
​
1. Switch to the analysis workbench and attach the material to the part.
2. Apply restraints to the fixed faces and a load to the loaded face.
3. Mesh the part with a defined element size.
4. Create a static case, compute, and inspect the stress plot.

**Gotcha:** Coarse mesh on thin features under-reports peak stress; refine local mesh size on fillets before trusting the result.

### Recipe 5: Generate a 2D drawing from the model

Produce dimensioned views for manufacturing release.

1. File > New > Drawing, choose an ISO or ASME sheet size.
2. Insert a front view, then project top and side views.
3. Add dimensions with the Dimensioning tool and tidy annotation stacking.
4. Place a title block and export to PDF or DXF.

**Gotcha:** Drawing views link to the saved model state; save the CATPart before updating views or you will dimension stale geometry.

### Recipe 6: Import a STEP file and heal the geometry

Bring in supplier geometry and fix gaps before assembly.

1. Open the STEP file through File > Open and select the AP203 or AP214 profile.
2. Run Healing on the imported body and review the gap report.
3. Use Join or Fill to close open edges reported by the checker.
4. Re-run the check and save as a native CATPart.

**Gotcha:** Healing can silently move faces; compare key dimensions to the supplier drawing after the operation.

## FAQ

### Can I open a native CATIA V5 CATPart in later releases?

Newer releases can read older CATPart and CATProduct files, but backwards saving is limited; keep an export in STEP for older seats.

### Why does my assembly show as fully constrained but still move?

Degrees of freedom hidden by flexible sub-assemblies or under-constrained child parts still allow motion; expand the tree and check each component's constraint status.

### What file format should I use to hand off to a CAM programmer?
​
Neutral STEP AP214 or an IGES surface export preserves geometry without exposing the feature tree; send the native file only when the recipient runs compatible software.

### How do I reduce the size of a heavy assembly for review?

Use the cache and lightweight representation modes, or create a CGR visual file for sharing without full geometry.

## Notes

Dassault Catia is a registered trademark of Dassault Systemes. All product names and file formats referenced here belong to their respective owners; screen behavior varies by release and installed workbenches.

<!-- m:9c361b47f6 -->
