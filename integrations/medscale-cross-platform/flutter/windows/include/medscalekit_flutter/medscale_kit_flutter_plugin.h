#ifndef FLUTTER_PLUGIN_MEDSCALE_KIT_FLUTTER_PLUGIN_H_
#define FLUTTER_PLUGIN_MEDSCALE_KIT_FLUTTER_PLUGIN_H_

#include <flutter/method_channel.h>
#include <flutter/plugin_registrar_windows.h>

#include <memory>

#if defined(FLUTTER_PLUGIN_IMPL)
#define FLUTTER_PLUGIN_EXPORT __declspec(dllexport)
#else
#define FLUTTER_PLUGIN_EXPORT __declspec(dllimport)
#endif

namespace medscalekit_flutter {

class MedScaleKitFlutterPlugin : public flutter::Plugin {
 public:
  static void RegisterWithRegistrar(flutter::PluginRegistrarWindows* registrar);

  MedScaleKitFlutterPlugin();
  ~MedScaleKitFlutterPlugin() override;

  MedScaleKitFlutterPlugin(const MedScaleKitFlutterPlugin&) = delete;
  MedScaleKitFlutterPlugin& operator=(const MedScaleKitFlutterPlugin&) = delete;

 private:
  void HandleMethodCall(
      const flutter::MethodCall<flutter::EncodableValue>& method_call,
      std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>> result);
};

}  // namespace medscalekit_flutter

extern "C" FLUTTER_PLUGIN_EXPORT void
MedScaleKitFlutterPluginRegisterWithRegistrar(
    FlutterDesktopPluginRegistrarRef registrar);

#endif
