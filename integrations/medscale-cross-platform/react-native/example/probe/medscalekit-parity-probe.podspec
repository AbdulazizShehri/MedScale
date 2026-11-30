require "json"

package = JSON.parse(File.read(File.join(__dir__, "package.json")))

# Example-only pod: the direct MedScaleKit probe for the parity app. It links the
# same MedScaleKit Swift package product as the MedScaleKitRN bridge pod (#4478),
# so CocoaPods resolves one MedScaleKit version for both. Override the source
# with MEDSCALEKIT_SPM_URL / MEDSCALEKIT_SPM_MINIMUM_VERSION when the bridge pod
# is pointed at another revision.
medscalekit_swift_package_url = ENV.fetch(
  "MEDSCALEKIT_SPM_URL", "https://github.com/AbdulazizShehri/MedScale.git"
)
medscalekit_swift_package_minimum_version = ENV.fetch(
  "MEDSCALEKIT_SPM_MINIMUM_VERSION", "3.2.0"
)

Pod::Spec.new do |s|
  s.name          = "medscalekit-parity-probe"
  s.version       = package["version"]
  s.summary       = package["description"]
  s.homepage      = "https://github.com/AbdulazizShehri/MedScale"
  s.license       = package["license"]
  s.authors       = "MedScale"
  s.source        = { :path => "." }
  s.platforms     = { :ios => "17.0" }
  s.swift_version = "5.0"
  s.source_files  = "ios/**/*.{h,m,mm,swift}"
  s.pod_target_xcconfig = { "DEFINES_MODULE" => "YES" }

  if respond_to?(:install_modules_dependencies, true)
    install_modules_dependencies(s)
  else
    s.dependency "React-Core"
  end

  unless respond_to?(:spm_dependency, true)
    raise "medscalekit-parity-probe needs React Native 0.77 or later (spm_dependency)."
  end

  spm_dependency(
    s,
    url: medscalekit_swift_package_url,
    requirement: {
      kind: "upToNextMajorVersion",
      minimumVersion: medscalekit_swift_package_minimum_version,
    },
    products: ["MedScaleKit"]
  )
end
