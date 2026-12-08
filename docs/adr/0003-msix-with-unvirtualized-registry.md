# Ship as MSIX and request unvirtualized registry writes

The Store signs MSIX packages for free, while an EXE/MSI needs a paid code-signing certificate. MSIX virtualizes HKCU writes, which would silently stop Meeting Mode from turning off Ducking, so the package requests the restricted `unvirtualizedResources` capability. If the Store refuses it, the app falls back to opening Windows Sound settings for the user to change Ducking themselves.
