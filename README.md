<h1 align="center">Itk Snap - 3D Medical Image Segmentation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Itk Snap - medical image segmentation, 3D anatomical models, active contour segmentation, NIfTI analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Itk Snap on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://derekozcan64.github.io/itk-snap/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Itk Snap

ITK-SNAP is an open-source application from the ITK-SNAP project for segmenting anatomical structures in 3D medical images. Researchers load MRI, CT, and other volumes, then combine manual tracing with active contour tools to produce labeled segmentations and surface meshes.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 4 GB | 16 GB for large volumes |
| GPU | OpenGL 2.1 capable | Dedicated GPU with OpenGL 3.3 |
| Storage | 1 GB free | 10 GB SSD for image stacks |
| Image formats | NIfTI (.nii, .nii.gz), DICOM series | NIfTI plus DICOM with full metadata |

## Recipes

### Recipe 1: Load a NIfTI volume and set the display orientation
​
Get a NIfTI scan open and aligned in the three orthogonal views.

1. Choose File > Open Main Image and select the .nii or .nii.gz file.
2. In the Image Information dialog, confirm the voxel spacing and origin values.
3. Use the View menu to pick Axial, Coronal, and Sagittal layouts for the slice windows.
4. Press the crosshair tool to link the cursor position across all three views.

**Gotcha:** A volume with missing or zero spacing loads with distorted proportions, so verify the header before tracing anything.

### Recipe 2: Perform manual tracing of a structure with the polygon tool

Outline a structure slice by slice to build a manual segmentation.

1. Open the Segmentation menu and select the active label from the label list.
2. Switch the segmentation mode to Manual and enable the Polygon drawing tool.
3. Click points around the structure boundary in each slice, then close the polygon.
4. Press Accept to commit the polygon and move to the next slice with the mouse wheel.

**Gotcha:** Polygons are committed per slice, so an accidental double-click before closing creates a stray vertex you must delete with the Undo button.

### Recipe 3: Run active contour segmentation from a seed region
​
Grow a segmentation automatically from a small hand-drawn seed.

1. Use the Paintbrush tool to mark a small interior seed on one label.
2. Choose Segmentation > Active Contour and set the evolution parameters in the dialog.
3. Press the Play button to run iterations, watching the contour expand in each view.
4. Stop the evolution and press Accept when the boundary reaches the structure edge.

**Gotcha:** Active contours leak through weak boundaries after too many iterations, so cap the iteration count or lower the smoothing weight.

### Recipe 4: Import a DICOM series into a single volume

Assemble a folder of DICOM slices into one 3D dataset.

1. Choose File > Open Main Image and navigate to the folder of .dcm files.
2. Select the DICOM series from the listing dialog when multiple series appear.
3. Verify slice order and spacing in the Image Information dialog.
4. Save the assembled volume as NIfTI with File > Save Main Image.

**Gotcha:** Mixing series or localizer scans in one folder merges slices out of order, so confirm the series description before loading.

### Recipe 5: Correct and smooth a finished label with morphological tools

Clean edges and fill interior holes on an existing label.

1. Select the target label from the label table in the Segmentation panel.
2. Choose Segmentation > Morphological Operations and pick Fill Holes.
3. Apply a small number of binary smoothing iterations to round the surface.
4. Review the result in the 3D view and touch up any gaps with the Paintbrush.

**Gotcha:** Fill Holes operates on the active label only, so repeated runs on the wrong label silently alter the wrong structure.

### Recipe 6: Export a label map and surface mesh for downstream analysis

Produce a segmentation volume and a 3D mesh file for other tools.
​
1. Choose Segmentation > Save Segmentation Image and select NIfTI as the format.
2. Open the 3D mesh export entry in the Mesh menu and pick the label to convert.
3. Set the mesh smoothing level in the export dialog and choose STL or VTK output.
4. Save both files into the same study folder for the analysis pipeline.

**Gotcha:** Mesh export builds a surface from the label boundary, so unsmoothed voxel steps carry over into the STL unless you raise the smoothing setting.

## FAQ

### Can I undo a polygon or brush stroke after committing it?

The Undo button steps back through committed segmentation changes, including accepted polygons and brush strokes, up to the browser cache limit for the current session.

### How do I fix a NIfTI file that shows the wrong left-right orientation?

Open the Image Information dialog and adjust the orientation setting, then reload the file. Incorrect direction cosines in the header cause flipped views, so compare against the DICOM source when possible.

### Do segmentations carry over when I switch between labels?

Each label has its own voxel map, and the active label is selected in the label table. Switching labels shows the matching overlay only when the visibility boxes are enabled.

### Can ITK-SNAP open very large CT stacks without splitting them?

Large stacks load if RAM is sufficient, since the full volume is held in memory. For stacks above roughly 8 GB, reduce the volume or work with downsized copies.

## Notes

ITK-SNAP is developed and distributed by the ITK-SNAP project at the University of Pennsylvania. NIfTI, DICOM, STL, and VTK refer to their respective format owners; Windows is a trademark of Microsoft Corporation.

<!-- m:aec8c3a9c5 -->

