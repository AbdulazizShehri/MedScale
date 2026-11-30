# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/service/proto/generated/kserve_v2_pb2.py): regenerated for medscale.kserve.v2.
# -*- coding: utf-8 -*-
"""Generated protocol buffer code for kserve_v2.proto."""
from medscale_clinical._optional_deps import optional_symbol as _optional_symbol
try:
    from google.protobuf import descriptor as _descriptor
    from google.protobuf import descriptor_pool as _descriptor_pool
    from google.protobuf import runtime_version as _runtime_version
    from google.protobuf import symbol_database as _symbol_database
    from google.protobuf.internal import builder as _builder
    _runtime_version.ValidateProtobufRuntimeVersion(
        _runtime_version.Domain.PUBLIC,
        6,
        33,
        5,
        '',
        'kserve_v2.proto'
    )

    _sym_db = _symbol_database.Default()

    DESCRIPTOR = _descriptor_pool.Default().AddSerializedFile(b'\n\x0fkserve_v2.proto\x12\x12medscale.kserve.v2"\xbf\x07\n\x11ModelInferRequest\x12\x12\n\nmodel_name\x18\x01 \x01(\t\x12\x15\n\rmodel_version\x18\x02 \x01(\t\x12\n\n\x02id\x18\x03 \x01(\t\x12I\n\nparameters\x18\x04 \x03(\x0b25.medscale.kserve.v2.ModelInferRequest.ParametersEntry\x12F\n\x06inputs\x18\x05 \x03(\x0b26.medscale.kserve.v2.ModelInferRequest.InferInputTensor\x12Q\n\x07outputs\x18\x06 \x03(\x0b2@.medscale.kserve.v2.ModelInferRequest.InferRequestedOutputTensor\x12\x1a\n\x12raw_input_contents\x18\x07 \x03(\x0c\x1a\xaf\x02\n\x10InferInputTensor\x12\x0c\n\x04name\x18\x01 \x01(\t\x12\x10\n\x08datatype\x18\x02 \x01(\t\x12\r\n\x05shape\x18\x03 \x03(\x03\x12Z\n\nparameters\x18\x04 \x03(\x0b2F.medscale.kserve.v2.ModelInferRequest.InferInputTensor.ParametersEntry\x129\n\x08contents\x18\x05 \x01(\x0b2\'.medscale.kserve.v2.InferTensorContents\x1aU\n\x0fParametersEntry\x12\x0b\n\x03key\x18\x01 \x01(\t\x121\n\x05value\x18\x02 \x01(\x0b2".medscale.kserve.v2.InferParameter:\x028\x01\x1a\xe7\x01\n\x1aInferRequestedOutputTensor\x12\x0c\n\x04name\x18\x01 \x01(\t\x12d\n\nparameters\x18\x02 \x03(\x0b2P.medscale.kserve.v2.ModelInferRequest.InferRequestedOutputTensor.ParametersEntry\x1aU\n\x0fParametersEntry\x12\x0b\n\x03key\x18\x01 \x01(\t\x121\n\x05value\x18\x02 \x01(\x0b2".medscale.kserve.v2.InferParameter:\x028\x01\x1aU\n\x0fParametersEntry\x12\x0b\n\x03key\x18\x01 \x01(\t\x121\n\x05value\x18\x02 \x01(\x0b2".medscale.kserve.v2.InferParameter:\x028\x01"\x8b\x05\n\x12ModelInferResponse\x12\x12\n\nmodel_name\x18\x01 \x01(\t\x12\x15\n\rmodel_version\x18\x02 \x01(\t\x12\n\n\x02id\x18\x03 \x01(\t\x12J\n\nparameters\x18\x04 \x03(\x0b26.medscale.kserve.v2.ModelInferResponse.ParametersEntry\x12I\n\x07outputs\x18\x05 \x03(\x0b28.medscale.kserve.v2.ModelInferResponse.InferOutputTensor\x12\x1b\n\x13raw_output_contents\x18\x06 \x03(\x0c\x1a\xb2\x02\n\x11InferOutputTensor\x12\x0c\n\x04name\x18\x01 \x01(\t\x12\x10\n\x08datatype\x18\x02 \x01(\t\x12\r\n\x05shape\x18\x03 \x03(\x03\x12\\\n\nparameters\x18\x04 \x03(\x0b2H.medscale.kserve.v2.ModelInferResponse.InferOutputTensor.ParametersEntry\x129\n\x08contents\x18\x05 \x01(\x0b2\'.medscale.kserve.v2.InferTensorContents\x1aU\n\x0fParametersEntry\x12\x0b\n\x03key\x18\x01 \x01(\t\x121\n\x05value\x18\x02 \x01(\x0b2".medscale.kserve.v2.InferParameter:\x028\x01\x1aU\n\x0fParametersEntry\x12\x0b\n\x03key\x18\x01 \x01(\t\x121\n\x05value\x18\x02 \x01(\x0b2".medscale.kserve.v2.InferParameter:\x028\x01"i\n\x0eInferParameter\x12\x14\n\nbool_param\x18\x01 \x01(\x08H\x00\x12\x15\n\x0bint64_param\x18\x02 \x01(\x03H\x00\x12\x16\n\x0cstring_param\x18\x03 \x01(\tH\x00B\x12\n\x10parameter_choice"\xd0\x01\n\x13InferTensorContents\x12\x15\n\rbool_contents\x18\x01 \x03(\x08\x12\x14\n\x0cint_contents\x18\x02 \x03(\x05\x12\x16\n\x0eint64_contents\x18\x03 \x03(\x03\x12\x15\n\ruint_contents\x18\x04 \x03(\r\x12\x17\n\x0fuint64_contents\x18\x05 \x03(\x04\x12\x15\n\rfp32_contents\x18\x06 \x03(\x02\x12\x15\n\rfp64_contents\x18\x07 \x03(\x01\x12\x16\n\x0ebytes_contents\x18\x08 \x03(\x0cb\x06proto3')

    _globals = globals()
    _builder.BuildMessageAndEnumDescriptors(DESCRIPTOR, _globals)
    _builder.BuildTopDescriptorsAndMessages(DESCRIPTOR, 'medscale_clinical.service.proto.generated.kserve_v2_pb2', _globals)
    if not _descriptor._USE_C_DESCRIPTORS:
        DESCRIPTOR._loaded_options = None
except ImportError:
    DESCRIPTOR = _optional_symbol("google.protobuf", "descriptor", extra="service")
