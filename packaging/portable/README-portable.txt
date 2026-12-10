Open Photo AI Portable

This copy is portable: everything the application writes is kept in the "data" folder next to
OpenPhotoAI.exe and opai.exe. The folder is created on first launch; you don't need to make it.

  data\app\    models, TensorRT engines, cache, logs, settings, the single-instance lock
  data\deps\   ONNX Runtime, and CUDA / cuDNN / TensorRT on NVIDIA machines
  data\temp\   temporary files

Nothing is written to %LOCALAPPDATA%, %APPDATA% or %TEMP%. Copy or move the whole folder to take the
application, its downloads and its settings with you. The folder must be writable: do not put it under
"Program Files" (the application will tell you if it can't write there).

Set the OPAI_HOME environment variable to keep the data in another folder instead.

This is a modified version of Open Photo AI (https://github.com/vegidio/open-photo-ai), licensed under
the GNU AGPL-3.0. Source code: https://github.com/infolific/open-photo-ai-Portable
