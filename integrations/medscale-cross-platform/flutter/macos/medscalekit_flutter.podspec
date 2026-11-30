Pod::Spec.new do |s|
  s.name             = 'medscalekit_flutter'
  s.version          = '0.1.0'
  s.summary          = 'Local-first MedScale token classification for Flutter.'
  s.description      = <<-DESC
Typed Dart FFI bindings and offline platform registration for MedScale.
                       DESC
  s.homepage         = 'https://github.com/AbdulazizShehri/MedScale'
  s.license          = { :type => 'Apache-2.0', :file => '../../../LICENSE' }
  s.author           = { 'Maziyar Panahi' => 'maziyar.panahi@iscpif.fr' }
  s.source           = { :path => '.' }
  s.source_files     = 'Classes/**/*'
  s.dependency 'FlutterMacOS'
  s.dependency 'onnxruntime-c', '1.20.0'
  s.platform = :osx, '11.0'
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
    'GCC_C_LANGUAGE_STANDARD' => 'c11',
    'GCC_PREPROCESSOR_DEFINITIONS' => '$(inherited) MEDSCALE_FFI_BUILDING_LIBRARY=1 MEDSCALE_FFI_ONNXRUNTIME=1'
  }
  s.swift_version = '5.0'
end
