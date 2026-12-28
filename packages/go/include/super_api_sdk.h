#ifndef SUPER_API_SDK_H
#define SUPER_API_SDK_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct SuperApiCClient SuperApiCClient;

SuperApiCClient *super_api_client_new(const char *config_json, char **err_out);
void super_api_client_free(SuperApiCClient *client);
char *super_api_dispatch_json(const SuperApiCClient *client, const char *command_json);
void super_api_string_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* SUPER_API_SDK_H */
