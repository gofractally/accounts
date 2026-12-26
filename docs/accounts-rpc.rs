/// @action serveSys
/// @brief Serve account queries and the Accounts site.
/// @param request Incoming request, including the host, resource and query body.
/// @auth The HTTP router forwards requests to accounts+1.
/// @return HTTP response when handled. An unmatched request can fall through.
fn serveSys() {}

/// @type BasicHttpRequest
/// @brief Request received by the HTTP router.
/// @field host Target host including service name.
/// @field method HTTP method.
/// @field target Resource and optional query string.
/// @field contentType Media type of the incoming body.
/// @field headers Forwarded request headers.
/// @field body Raw request bytes.
struct BasicHttpRequest;

/// @type HttpHeader
/// @brief An HTTP header pair.
/// @field name Header name.
/// @field value Header value.
struct HttpHeader;

/// @type BasicHttpReply
/// @brief Response returned to the HTTP router.
/// @field status HTTP response status.
/// @field contentType Media type of the response.
/// @field headers Additional response headers.
/// @field body Response bytes.
struct BasicHttpReply;
