import "@typespec/http";
using Http;

@service
namespace Multipart;

model UploadParts {
  name: HttpPart<string>;
  file: HttpPart<bytes>;
  tags?: HttpPart<string>[];
}

model Receipt {
  id: string;
}

@post
@route("/uploads")
op upload(@header contentType: "multipart/form-data", @multipartBody body: UploadParts): Receipt;
