#include <gtk/gtk.h>
#include <webkit2/webkit2.h>
#include <jsc/jsc.h>
#include <string.h>
#include <unistd.h>

extern char *void_request(const char *input);
extern void void_free(char *reply);
extern const guint8 *void_asset(int asset, size_t *length);

#define APP_URI "void-ui://app/index.html"

typedef struct {
    char *input;
    JSCContext *context;
    WebKitScriptMessageReply *reply;
    guint *pending;
} Request;

static void request_free(gpointer data) {
    Request *request = data;
    g_free(request->input);
    g_object_unref(request->context);
    webkit_script_message_reply_unref(request->reply);
    g_free(request);
}

static void run_request(GTask *task, gpointer source, gpointer data, GCancellable *cancel) {
    (void) source;
    (void) cancel;
    Request *request = data;
    g_task_return_pointer(task, void_request(request->input), (GDestroyNotify) void_free);
}

static void finish_request(GObject *source, GAsyncResult *result, gpointer data) {
    (void) source;
    (void) data;
    GTask *task = G_TASK(result);
    Request *request = g_task_get_task_data(task);
    char *response = g_task_propagate_pointer(task, NULL);
    JSCValue *value = jsc_value_new_string(request->context, response);
    webkit_script_message_reply_return_value(request->reply, value);
    g_object_unref(value);
    void_free(response);
    (*request->pending)--;
}

static gboolean native_message(WebKitUserContentManager *manager, JSCValue *value,
                               WebKitScriptMessageReply *reply, WebKitWebView *view) {
    (void) manager;
    guint *pending = g_object_get_data(G_OBJECT(view), "void-pending");
    if (g_strcmp0(webkit_web_view_get_uri(view), APP_URI) != 0 || !jsc_value_is_string(value) || *pending >= 8) {
        webkit_script_message_reply_return_error_message(reply, "Local request rejected");
        return TRUE;
    }
    char *input = jsc_value_to_string(value);
    if (input == NULL || strlen(input) > 8192) {
        g_free(input);
        webkit_script_message_reply_return_error_message(reply, "Local request is too large");
        return TRUE;
    }
    Request *request = g_new0(Request, 1);
    request->input = input;
    request->context = g_object_ref(jsc_value_get_context(value));
    request->reply = webkit_script_message_reply_ref(reply);
    request->pending = pending;
    (*pending)++;
    GTask *task = g_task_new(view, NULL, finish_request, NULL);
    g_task_set_task_data(task, request, request_free);
    g_task_run_in_thread(task, run_request);
    g_object_unref(task);
    return TRUE;
}

static void serve_asset(WebKitURISchemeRequest *request, gpointer data) {
    (void) data;
    const char *uri = webkit_uri_scheme_request_get_uri(request);
    const char *uris[] = { APP_URI, "void-ui://app/app.js", "void-ui://app/app.css" };
    const char *types[] = { "text/html", "text/javascript", "text/css" };
    for (int i = 0; i < 3; i++) {
        if (g_strcmp0(uri, uris[i]) != 0) continue;
        size_t length = 0;
        const guint8 *bytes = void_asset(i, &length);
        GInputStream *stream = g_memory_input_stream_new_from_data(bytes, (gssize) length, NULL);
        webkit_uri_scheme_request_finish(request, stream, (gint64) length, types[i]);
        g_object_unref(stream);
        return;
    }
    GError *error = g_error_new_literal(G_IO_ERROR, G_IO_ERROR_NOT_FOUND, "Unknown local resource");
    webkit_uri_scheme_request_finish_error(request, error);
    g_error_free(error);
}

static gboolean decide_policy(WebKitWebView *view, WebKitPolicyDecision *decision,
                              WebKitPolicyDecisionType type, gpointer data) {
    (void) view;
    (void) data;
    if (type == WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION) {
        WebKitNavigationAction *action = webkit_navigation_policy_decision_get_navigation_action(
            WEBKIT_NAVIGATION_POLICY_DECISION(decision));
        const char *uri = webkit_uri_request_get_uri(webkit_navigation_action_get_request(action));
        if (g_strcmp0(uri, APP_URI) == 0) return FALSE;
    }
    if (type == WEBKIT_POLICY_DECISION_TYPE_RESPONSE) {
        WebKitURIRequest *request = webkit_response_policy_decision_get_request(WEBKIT_RESPONSE_POLICY_DECISION(decision));
        if (g_strcmp0(webkit_uri_request_get_uri(request), APP_URI) == 0) return FALSE;
    }
    webkit_policy_decision_ignore(decision);
    return TRUE;
}

static gboolean deny_permission(WebKitWebView *view, WebKitPermissionRequest *request, gpointer data) {
    (void) view;
    (void) data;
    webkit_permission_request_deny(request);
    return TRUE;
}

int void_window(void) {
    if (geteuid() == 0) {
        g_printerr("Run VOID as a regular user\n");
        return 1;
    }
    g_set_prgname("void-desktop");
    g_set_application_name("VOID");
    if (!gtk_init_check(NULL, NULL)) {
        g_printerr("Could not open a Wayland or X11 display\n");
        return 1;
    }
    WebKitWebContext *context = webkit_web_context_new_ephemeral();
    WebKitSecurityManager *security = webkit_web_context_get_security_manager(context);
    webkit_security_manager_register_uri_scheme_as_secure(security, "void-ui");
    webkit_security_manager_register_uri_scheme_as_cors_enabled(security, "void-ui");
    webkit_web_context_register_uri_scheme(context, "void-ui", serve_asset, NULL, NULL);
    WebKitWebView *view = WEBKIT_WEB_VIEW(webkit_web_view_new_with_context(context));
    g_object_unref(context);
    WebKitSettings *settings = webkit_web_view_get_settings(view);
    webkit_settings_set_enable_developer_extras(settings, FALSE);
    webkit_settings_set_allow_file_access_from_file_urls(settings, FALSE);
    webkit_settings_set_allow_universal_access_from_file_urls(settings, FALSE);
    webkit_settings_set_javascript_can_open_windows_automatically(settings, FALSE);

    GtkWidget *window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(window), "VOID");
    gtk_window_set_default_size(GTK_WINDOW(window), 1200, 800);
    gtk_widget_set_size_request(window, 640, 500);
    GdkRGBA background = { 0.067, 0.082, 0.093, 1 };
    webkit_web_view_set_background_color(view, &background);
    g_object_set_data_full(G_OBJECT(view), "void-pending", g_new0(guint, 1), g_free);
    WebKitUserContentManager *manager = webkit_web_view_get_user_content_manager(view);
    g_signal_connect_object(manager, "script-message-with-reply-received::voidNative", G_CALLBACK(native_message), view, 0);
    if (!webkit_user_content_manager_register_script_message_handler_with_reply(manager, "voidNative", NULL)) {
        g_printerr("Could not register the local application bridge\n");
        return 1;
    }
    g_signal_connect(view, "decide-policy", G_CALLBACK(decide_policy), NULL);
    g_signal_connect(view, "permission-request", G_CALLBACK(deny_permission), NULL);
    g_signal_connect(window, "destroy", G_CALLBACK(gtk_main_quit), NULL);
    gtk_container_add(GTK_CONTAINER(window), GTK_WIDGET(view));
    gtk_widget_show_all(window);
    webkit_web_view_load_uri(view, APP_URI);
    gtk_main();
    return 0;
}
