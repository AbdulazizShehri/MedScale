// React Native CLI autolinking for the example-only parity probe.
module.exports = {
  dependency: {
    platforms: {
      ios: {},
      android: {
        sourceDir: "android",
        packageImportPath:
          "import com.medscale.medscalekit.parityprobe.MedScaleKitParityProbePackage;",
        packageInstance: "new MedScaleKitParityProbePackage()",
      },
    },
  },
};
