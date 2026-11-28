import "@typespec/http";
using Http;

@service
@useAuth(BasicAuth | ApiKeyAuth<ApiKeyLocation.query, "key">)
namespace ApiKeys;

model Reply { message: string; }

@get @route("/hello")
op hello(@query name?: string): Reply;
