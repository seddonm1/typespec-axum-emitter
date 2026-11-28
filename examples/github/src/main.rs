//! Runs the full GitHub REST route table with a sample response for `GET /zen`.

pub mod git_hub_api;

use axum::extract::State;
use axum::http::StatusCode;
use git_hub_api::{GitHubApi, types};

/// Supplies the example response and stubs for the remaining GitHub handlers.
struct Stub;

impl GitHubApi for Stub {
    type State = ();

    type EmojisGetBody = ();
    type ReposListLanguagesBody = ();
    async fn meta_root(_state: State<Self::State>) -> Result<types::Root, StatusCode> {
        unimplemented!()
    }

    async fn security_advisories_list_global_advisories(
        _state: State<Self::State>,
        _query: types::SecurityAdvisoriesListGlobalAdvisoriesQuery,
    ) -> types::SecurityAdvisoriesListGlobalAdvisoriesResponse {
        unimplemented!()
    }

    async fn security_advisories_get_global_advisory(
        _state: State<Self::State>,
        _ghsa_id: axum::extract::Path<String>,
    ) -> types::SecurityAdvisoriesGetGlobalAdvisoryResponse {
        unimplemented!()
    }

    async fn agent_automations_list_automations(
        _state: State<Self::State>,
        _query: types::AgentAutomationsListAutomationsQuery,
    ) -> types::AgentAutomationsListAutomationsResponse {
        unimplemented!()
    }

    async fn agent_automations_list_repo_automations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsListRepoAutomationsPath>,
        _query: types::AgentAutomationsListRepoAutomationsQuery,
    ) -> types::AgentAutomationsListRepoAutomationsResponse {
        unimplemented!()
    }

    async fn agent_automations_create_repo_automation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsCreateRepoAutomationPath>,
        _body: types::AgentAutomationsCreateRepoAutomation,
    ) -> types::AgentAutomationsCreateRepoAutomationResponse {
        unimplemented!()
    }

    async fn agent_automations_list_available_repo_automation_tools(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsListAvailableRepoAutomationToolsPath>,
    ) -> types::AgentAutomationsListAvailableRepoAutomationToolsResponse {
        unimplemented!()
    }

    async fn agent_automations_list_available_repo_automation_triggers(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsListAvailableRepoAutomationTriggersPath>,
    ) -> types::AgentAutomationsListAvailableRepoAutomationTriggersResponse {
        unimplemented!()
    }

    async fn agent_automations_delete_repo_automation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsDeleteRepoAutomationPath>,
    ) -> types::AgentAutomationsDeleteRepoAutomationResponse {
        unimplemented!()
    }

    async fn agent_automations_get_repo_automation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsGetRepoAutomationPath>,
    ) -> types::AgentAutomationsGetRepoAutomationResponse {
        unimplemented!()
    }

    async fn agent_automations_edit_repo_automation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsEditRepoAutomationPath>,
        _body: types::AgentAutomationsEditRepoAutomation,
    ) -> types::AgentAutomationsEditRepoAutomationResponse {
        unimplemented!()
    }

    async fn agent_automations_list_automation_revisions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsListAutomationRevisionsPath>,
        _query: types::AgentAutomationsListAutomationRevisionsQuery,
    ) -> types::AgentAutomationsListAutomationRevisionsResponse {
        unimplemented!()
    }

    async fn agent_automations_get_automation_revision(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsGetAutomationRevisionPath>,
    ) -> types::AgentAutomationsGetAutomationRevisionResponse {
        unimplemented!()
    }

    async fn agent_automations_list_repo_automation_tasks(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsListRepoAutomationTasksPath>,
        _query: types::AgentAutomationsListRepoAutomationTasksQuery,
    ) -> types::AgentAutomationsListRepoAutomationTasksResponse {
        unimplemented!()
    }

    async fn agent_automations_create_repo_automation_task(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentAutomationsCreateRepoAutomationTaskPath>,
        _body: types::AgentAutomationsCreateRepoAutomationTask,
    ) -> types::AgentAutomationsCreateRepoAutomationTaskResponse {
        unimplemented!()
    }

    async fn agent_merge_delete_agent_merge_enrollment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentMergeDeleteAgentMergeEnrollmentPath>,
    ) -> types::AgentMergeDeleteAgentMergeEnrollmentResponse {
        unimplemented!()
    }

    async fn agent_merge_get_agent_merge_enrollment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentMergeGetAgentMergeEnrollmentPath>,
    ) -> types::AgentMergeGetAgentMergeEnrollmentResponse {
        unimplemented!()
    }

    async fn agent_merge_put_agent_merge_enrollment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentMergePutAgentMergeEnrollmentPath>,
        _body: types::AgentMergePutAgentMergeEnrollment,
    ) -> types::AgentMergePutAgentMergeEnrollmentResponse {
        unimplemented!()
    }

    async fn agent_tasks_list_tasks_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentTasksListTasksForRepoPath>,
        _query: types::AgentTasksListTasksForRepoQuery,
    ) -> types::AgentTasksListTasksForRepoResponse {
        unimplemented!()
    }

    async fn agent_tasks_create_task_in_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentTasksCreateTaskInRepoPath>,
        _body: types::AgentTasksCreateTaskInRepo,
    ) -> types::AgentTasksCreateTaskInRepoResponse {
        unimplemented!()
    }

    async fn agent_tasks_get_task_by_repo_and_id(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentTasksGetTaskByRepoAndIdPath>,
    ) -> types::AgentTasksGetTaskByRepoAndIdResponse {
        unimplemented!()
    }

    async fn agent_tasks_list_tasks(
        _state: State<Self::State>,
        _query: types::AgentTasksListTasksQuery,
    ) -> types::AgentTasksListTasksResponse {
        unimplemented!()
    }

    async fn agent_tasks_get_task_by_id(
        _state: State<Self::State>,
        _task_id: axum::extract::Path<String>,
    ) -> types::AgentTasksGetTaskByIdResponse {
        unimplemented!()
    }

    async fn apps_get_authenticated(
        _state: State<Self::State>,
    ) -> Result<types::IntegrationDetails, StatusCode> {
        unimplemented!()
    }

    async fn apps_create_from_manifest(
        _state: State<Self::State>,
        _code: axum::extract::Path<String>,
    ) -> types::AppsCreateFromManifestResponse {
        unimplemented!()
    }

    async fn apps_get_webhook_config_for_app(
        _state: State<Self::State>,
    ) -> Result<types::WebhookConfig, StatusCode> {
        unimplemented!()
    }

    async fn apps_update_webhook_config_for_app(
        _state: State<Self::State>,
        _body: types::AppsUpdateWebhookConfigForApp,
    ) -> Result<types::WebhookConfig, StatusCode> {
        unimplemented!()
    }

    async fn apps_list_webhook_deliveries(
        _state: State<Self::State>,
        _query: types::AppsListWebhookDeliveriesQuery,
    ) -> types::AppsListWebhookDeliveriesResponse {
        unimplemented!()
    }

    async fn apps_get_webhook_delivery(
        _state: State<Self::State>,
        _delivery_id: axum::extract::Path<i64>,
    ) -> types::AppsGetWebhookDeliveryResponse {
        unimplemented!()
    }

    async fn apps_redeliver_webhook_delivery(
        _state: State<Self::State>,
        _delivery_id: axum::extract::Path<i64>,
    ) -> types::AppsRedeliverWebhookDeliveryResponse {
        unimplemented!()
    }

    async fn apps_list_installation_requests_for_authenticated_app(
        _state: State<Self::State>,
        _query: types::AppsListInstallationRequestsForAuthenticatedAppQuery,
    ) -> types::AppsListInstallationRequestsForAuthenticatedAppResponse {
        unimplemented!()
    }

    async fn apps_list_installations(
        _state: State<Self::State>,
        _query: types::AppsListInstallationsQuery,
    ) -> types::AppsListInstallationsResponse {
        unimplemented!()
    }

    async fn apps_delete_installation(
        _state: State<Self::State>,
        _installation_id: axum::extract::Path<i64>,
    ) -> types::AppsDeleteInstallationResponse {
        unimplemented!()
    }

    async fn apps_get_installation(
        _state: State<Self::State>,
        _installation_id: axum::extract::Path<i64>,
    ) -> types::AppsGetInstallationResponse {
        unimplemented!()
    }

    async fn apps_create_installation_access_token(
        _state: State<Self::State>,
        _installation_id: axum::extract::Path<i64>,
        _body: types::AppsCreateInstallationAccessToken,
    ) -> types::AppsCreateInstallationAccessTokenResponse {
        unimplemented!()
    }

    async fn apps_unsuspend_installation(
        _state: State<Self::State>,
        _installation_id: axum::extract::Path<i64>,
    ) -> types::AppsUnsuspendInstallationResponse {
        unimplemented!()
    }

    async fn apps_suspend_installation(
        _state: State<Self::State>,
        _installation_id: axum::extract::Path<i64>,
    ) -> types::AppsSuspendInstallationResponse {
        unimplemented!()
    }

    async fn apps_delete_authorization(
        _state: State<Self::State>,
        _client_id: axum::extract::Path<String>,
        _body: types::AppsDeleteAuthorization,
    ) -> types::AppsDeleteAuthorizationResponse {
        unimplemented!()
    }

    async fn apps_delete_token(
        _state: State<Self::State>,
        _client_id: axum::extract::Path<String>,
        _body: types::AppsDeleteToken,
    ) -> types::AppsDeleteTokenResponse {
        unimplemented!()
    }

    async fn apps_reset_token(
        _state: State<Self::State>,
        _client_id: axum::extract::Path<String>,
        _body: types::AppsResetToken,
    ) -> types::AppsResetTokenResponse {
        unimplemented!()
    }

    async fn apps_check_token(
        _state: State<Self::State>,
        _client_id: axum::extract::Path<String>,
        _body: types::AppsCheckToken,
    ) -> types::AppsCheckTokenResponse {
        unimplemented!()
    }

    async fn apps_scope_token(
        _state: State<Self::State>,
        _client_id: axum::extract::Path<String>,
        _body: types::AppsScopeToken,
    ) -> types::AppsScopeTokenResponse {
        unimplemented!()
    }

    async fn apps_get_by_slug(
        _state: State<Self::State>,
        _app_slug: axum::extract::Path<String>,
    ) -> types::AppsGetBySlugResponse {
        unimplemented!()
    }

    async fn classroom_get_an_assignment(
        _state: State<Self::State>,
        _assignment_id: axum::extract::Path<i64>,
    ) -> types::ClassroomGetAnAssignmentResponse {
        unimplemented!()
    }

    async fn classroom_list_accepted_assignments_for_an_assignment(
        _state: State<Self::State>,
        _assignment_id: axum::extract::Path<i64>,
    ) -> types::ClassroomListAcceptedAssignmentsForAnAssignmentResponse {
        unimplemented!()
    }

    async fn classroom_get_assignment_grades(
        _state: State<Self::State>,
        _assignment_id: axum::extract::Path<i64>,
    ) -> types::ClassroomGetAssignmentGradesResponse {
        unimplemented!()
    }

    async fn classroom_list_classrooms(
        _state: State<Self::State>,
    ) -> types::ClassroomListClassroomsResponse {
        unimplemented!()
    }

    async fn classroom_get_a_classroom(
        _state: State<Self::State>,
        _classroom_id: axum::extract::Path<i64>,
    ) -> types::ClassroomGetAClassroomResponse {
        unimplemented!()
    }

    async fn classroom_list_assignments_for_a_classroom(
        _state: State<Self::State>,
        _classroom_id: axum::extract::Path<i64>,
    ) -> types::ClassroomListAssignmentsForAClassroomResponse {
        unimplemented!()
    }

    async fn codes_of_conduct_get_all_codes_of_conduct(
        _state: State<Self::State>,
    ) -> types::CodesOfConductGetAllCodesOfConductResponse {
        unimplemented!()
    }

    async fn codes_of_conduct_get_conduct_code(
        _state: State<Self::State>,
        _key: axum::extract::Path<String>,
    ) -> types::CodesOfConductGetConductCodeResponse {
        unimplemented!()
    }

    async fn credentials_revoke(
        _state: State<Self::State>,
        _body: types::CredentialsRevoke,
    ) -> types::CredentialsRevokeResponse {
        unimplemented!()
    }

    async fn emojis_get(
        _state: State<Self::State>,
    ) -> types::EmojisGetResponse<Self::EmojisGetBody> {
        unimplemented!()
    }

    async fn actions_get_actions_cache_retention_limit_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> types::ActionsGetActionsCacheRetentionLimitForEnterpriseResponse {
        unimplemented!()
    }

    async fn actions_set_actions_cache_retention_limit_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::ActionsSetActionsCacheRetentionLimitForEnterprise,
    ) -> types::ActionsSetActionsCacheRetentionLimitForEnterpriseResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_storage_limit_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> types::ActionsGetActionsCacheStorageLimitForEnterpriseResponse {
        unimplemented!()
    }

    async fn actions_set_actions_cache_storage_limit_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::ActionsSetActionsCacheStorageLimitForEnterprise,
    ) -> types::ActionsSetActionsCacheStorageLimitForEnterpriseResponse {
        unimplemented!()
    }

    async fn oidc_list_oidc_custom_property_inclusions_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> types::OidcListOidcCustomPropertyInclusionsForEnterpriseResponse {
        unimplemented!()
    }

    async fn oidc_create_oidc_custom_property_inclusion_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::OidcCreateOidcCustomPropertyInclusionForEnterprise,
    ) -> types::OidcCreateOidcCustomPropertyInclusionForEnterpriseResponse {
        unimplemented!()
    }

    async fn oidc_delete_oidc_custom_property_inclusion_for_enterprise(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OidcDeleteOidcCustomPropertyInclusionForEnterprisePath>,
    ) -> types::OidcDeleteOidcCustomPropertyInclusionForEnterpriseResponse {
        unimplemented!()
    }

    async fn code_security_get_configurations_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::CodeSecurityGetConfigurationsForEnterpriseQuery,
    ) -> types::CodeSecurityGetConfigurationsForEnterpriseResponse {
        unimplemented!()
    }

    async fn code_security_create_configuration_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::CodeSecurityCreateConfigurationForEnterprise,
    ) -> types::CodeSecurityCreateConfigurationForEnterpriseResponse {
        unimplemented!()
    }

    async fn code_security_get_default_configurations_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> Result<types::CodeSecurityDefaultConfigurations, StatusCode> {
        unimplemented!()
    }

    async fn code_security_delete_configuration_for_enterprise(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityDeleteConfigurationForEnterprisePath>,
    ) -> types::CodeSecurityDeleteConfigurationForEnterpriseResponse {
        unimplemented!()
    }

    async fn code_security_get_single_configuration_for_enterprise(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityGetSingleConfigurationForEnterprisePath>,
    ) -> types::CodeSecurityGetSingleConfigurationForEnterpriseResponse {
        unimplemented!()
    }

    async fn code_security_update_enterprise_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityUpdateEnterpriseConfigurationPath>,
        _body: types::CodeSecurityUpdateEnterpriseConfiguration,
    ) -> types::CodeSecurityUpdateEnterpriseConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_attach_enterprise_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityAttachEnterpriseConfigurationPath>,
        _body: types::CodeSecurityAttachEnterpriseConfiguration,
    ) -> types::CodeSecurityAttachEnterpriseConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_set_configuration_as_default_for_enterprise(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecuritySetConfigurationAsDefaultForEnterprisePath>,
        _body: types::CodeSecuritySetConfigurationAsDefaultForEnterprise,
    ) -> types::CodeSecuritySetConfigurationAsDefaultForEnterpriseResponse {
        unimplemented!()
    }

    async fn code_security_get_repositories_for_enterprise_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::CodeSecurityGetRepositoriesForEnterpriseConfigurationPath,
        >,
        _query: types::CodeSecurityGetRepositoriesForEnterpriseConfigurationQuery,
    ) -> types::CodeSecurityGetRepositoriesForEnterpriseConfigurationResponse {
        unimplemented!()
    }

    async fn copilot_copilot_enterprise_one_day_usage_metrics(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::CopilotCopilotEnterpriseOneDayUsageMetricsQuery,
    ) -> types::CopilotCopilotEnterpriseOneDayUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_copilot_enterprise_usage_metrics(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> types::CopilotCopilotEnterpriseUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_copilot_enterprise_repos_one_day_report(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::CopilotCopilotEnterpriseReposOneDayReportQuery,
    ) -> types::CopilotCopilotEnterpriseReposOneDayReportResponse {
        unimplemented!()
    }

    async fn copilot_copilot_enterprise_user_teams_one_day_report(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::CopilotCopilotEnterpriseUserTeamsOneDayReportQuery,
    ) -> types::CopilotCopilotEnterpriseUserTeamsOneDayReportResponse {
        unimplemented!()
    }

    async fn copilot_copilot_users_one_day_usage_metrics(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::CopilotCopilotUsersOneDayUsageMetricsQuery,
    ) -> types::CopilotCopilotUsersOneDayUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_copilot_users_usage_metrics(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> types::CopilotCopilotUsersUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_get_enterprise_code_review_policy(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
    ) -> types::CopilotGetEnterpriseCodeReviewPolicyResponse {
        unimplemented!()
    }

    async fn copilot_set_enterprise_code_review_policy(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::CopilotSetEnterpriseCodeReviewPolicy,
    ) -> types::CopilotSetEnterpriseCodeReviewPolicyResponse {
        unimplemented!()
    }

    async fn copilot_set_enterprise_coding_agent_policy(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::CopilotSetEnterpriseCodingAgentPolicy,
    ) -> types::CopilotSetEnterpriseCodingAgentPolicyResponse {
        unimplemented!()
    }

    async fn copilot_remove_organizations_from_enterprise_coding_agent_policy(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::CopilotRemoveOrganizationsFromEnterpriseCodingAgentPolicy,
    ) -> types::CopilotRemoveOrganizationsFromEnterpriseCodingAgentPolicyResponse {
        unimplemented!()
    }

    async fn copilot_add_organizations_to_enterprise_coding_agent_policy(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::CopilotAddOrganizationsToEnterpriseCodingAgentPolicy,
    ) -> types::CopilotAddOrganizationsToEnterpriseCodingAgentPolicyResponse {
        unimplemented!()
    }

    async fn dependabot_list_alerts_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::DependabotListAlertsForEnterpriseQuery,
    ) -> types::DependabotListAlertsForEnterpriseResponse {
        unimplemented!()
    }

    async fn dependabot_repository_access_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _query: types::DependabotRepositoryAccessForEnterpriseQuery,
    ) -> types::DependabotRepositoryAccessForEnterpriseResponse {
        unimplemented!()
    }

    async fn dependabot_update_repository_access_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::DependabotUpdateRepositoryAccessForEnterprise,
    ) -> types::DependabotUpdateRepositoryAccessForEnterpriseResponse {
        unimplemented!()
    }

    async fn dependabot_set_repository_access_default_level_for_enterprise(
        _state: State<Self::State>,
        _enterprise: axum::extract::Path<String>,
        _body: types::DependabotSetRepositoryAccessDefaultLevelForEnterprise,
    ) -> types::DependabotSetRepositoryAccessDefaultLevelForEnterpriseResponse {
        unimplemented!()
    }

    async fn activity_list_public_events(
        _state: State<Self::State>,
        _query: types::ActivityListPublicEventsQuery,
    ) -> types::ActivityListPublicEventsResponse {
        unimplemented!()
    }

    async fn activity_get_feeds(_state: State<Self::State>) -> Result<types::Feed, StatusCode> {
        unimplemented!()
    }

    async fn gists_list(
        _state: State<Self::State>,
        _query: types::GistsListQuery,
    ) -> types::GistsListResponse {
        unimplemented!()
    }

    async fn gists_create(
        _state: State<Self::State>,
        _body: types::GistsCreate,
    ) -> types::GistsCreateResponse {
        unimplemented!()
    }

    async fn gists_list_public(
        _state: State<Self::State>,
        _query: types::GistsListPublicQuery,
    ) -> types::GistsListPublicResponse {
        unimplemented!()
    }

    async fn gists_list_starred(
        _state: State<Self::State>,
        _query: types::GistsListStarredQuery,
    ) -> types::GistsListStarredResponse {
        unimplemented!()
    }

    async fn gists_delete(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
    ) -> types::GistsDeleteResponse {
        unimplemented!()
    }

    async fn gists_get(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
    ) -> types::GistsGetResponse {
        unimplemented!()
    }

    async fn gists_update(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
        _body: types::GistsUpdate,
    ) -> types::GistsUpdateResponse {
        unimplemented!()
    }

    async fn gists_list_comments(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
        _query: types::GistsListCommentsQuery,
    ) -> types::GistsListCommentsResponse {
        unimplemented!()
    }

    async fn gists_create_comment(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
        _body: types::GistsCreateComment,
    ) -> types::GistsCreateCommentResponse {
        unimplemented!()
    }

    async fn gists_delete_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GistsDeleteCommentPath>,
    ) -> types::GistsDeleteCommentResponse {
        unimplemented!()
    }

    async fn gists_get_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GistsGetCommentPath>,
    ) -> types::GistsGetCommentResponse {
        unimplemented!()
    }

    async fn gists_update_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GistsUpdateCommentPath>,
        _body: types::GistsUpdateComment,
    ) -> types::GistsUpdateCommentResponse {
        unimplemented!()
    }

    async fn gists_list_commits(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
        _query: types::GistsListCommitsQuery,
    ) -> types::GistsListCommitsResponse {
        unimplemented!()
    }

    async fn gists_list_forks(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
        _query: types::GistsListForksQuery,
    ) -> types::GistsListForksResponse {
        unimplemented!()
    }

    async fn gists_fork(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
    ) -> types::GistsForkResponse {
        unimplemented!()
    }

    async fn gists_unstar(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
    ) -> types::GistsUnstarResponse {
        unimplemented!()
    }

    async fn gists_check_is_starred(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
    ) -> types::GistsCheckIsStarredResponse {
        unimplemented!()
    }

    async fn gists_star(
        _state: State<Self::State>,
        _gist_id: axum::extract::Path<String>,
    ) -> types::GistsStarResponse {
        unimplemented!()
    }

    async fn gists_get_revision(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GistsGetRevisionPath>,
    ) -> types::GistsGetRevisionResponse {
        unimplemented!()
    }

    async fn gitignore_get_all_templates(
        _state: State<Self::State>,
    ) -> types::GitignoreGetAllTemplatesResponse {
        unimplemented!()
    }

    async fn gitignore_get_template(
        _state: State<Self::State>,
        _name: axum::extract::Path<String>,
    ) -> types::GitignoreGetTemplateResponse {
        unimplemented!()
    }

    async fn apps_list_repos_accessible_to_installation(
        _state: State<Self::State>,
        _query: types::AppsListReposAccessibleToInstallationQuery,
    ) -> types::AppsListReposAccessibleToInstallationResponse {
        unimplemented!()
    }

    async fn apps_revoke_installation_access_token(
        _state: State<Self::State>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn issues_list(
        _state: State<Self::State>,
        _query: types::IssuesListQuery,
    ) -> types::IssuesListResponse {
        unimplemented!()
    }

    async fn licenses_get_all_commonly_used(
        _state: State<Self::State>,
        _query: types::LicensesGetAllCommonlyUsedQuery,
    ) -> types::LicensesGetAllCommonlyUsedResponse {
        unimplemented!()
    }

    async fn licenses_get(
        _state: State<Self::State>,
        _license: axum::extract::Path<String>,
    ) -> types::LicensesGetResponse {
        unimplemented!()
    }

    async fn markdown_render(
        _state: State<Self::State>,
        _body: types::MarkdownRender,
    ) -> types::MarkdownRenderResponse {
        unimplemented!()
    }

    async fn markdown_render_raw(
        _state: State<Self::State>,
        _body: types::MarkdownRenderRaw,
    ) -> types::MarkdownRenderRawResponse {
        unimplemented!()
    }

    async fn apps_get_subscription_plan_for_account(
        _state: State<Self::State>,
        _account_id: axum::extract::Path<i64>,
    ) -> types::AppsGetSubscriptionPlanForAccountResponse {
        unimplemented!()
    }

    async fn apps_list_plans(
        _state: State<Self::State>,
        _query: types::AppsListPlansQuery,
    ) -> types::AppsListPlansResponse {
        unimplemented!()
    }

    async fn apps_list_accounts_for_plan(
        _state: State<Self::State>,
        _plan_id: axum::extract::Path<i64>,
        _query: types::AppsListAccountsForPlanQuery,
    ) -> types::AppsListAccountsForPlanResponse {
        unimplemented!()
    }

    async fn apps_get_subscription_plan_for_account_stubbed(
        _state: State<Self::State>,
        _account_id: axum::extract::Path<i64>,
    ) -> types::AppsGetSubscriptionPlanForAccountStubbedResponse {
        unimplemented!()
    }

    async fn apps_list_plans_stubbed(
        _state: State<Self::State>,
        _query: types::AppsListPlansStubbedQuery,
    ) -> types::AppsListPlansStubbedResponse {
        unimplemented!()
    }

    async fn apps_list_accounts_for_plan_stubbed(
        _state: State<Self::State>,
        _plan_id: axum::extract::Path<i64>,
        _query: types::AppsListAccountsForPlanStubbedQuery,
    ) -> types::AppsListAccountsForPlanStubbedResponse {
        unimplemented!()
    }

    async fn meta_get(_state: State<Self::State>) -> types::MetaGetResponse {
        unimplemented!()
    }

    async fn activity_list_public_events_for_repo_network(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityListPublicEventsForRepoNetworkPath>,
        _query: types::ActivityListPublicEventsForRepoNetworkQuery,
    ) -> types::ActivityListPublicEventsForRepoNetworkResponse {
        unimplemented!()
    }

    async fn activity_list_notifications_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::ActivityListNotificationsForAuthenticatedUserQuery,
    ) -> types::ActivityListNotificationsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_mark_notifications_as_read(
        _state: State<Self::State>,
        _body: types::ActivityMarkNotificationsAsRead,
    ) -> types::ActivityMarkNotificationsAsReadResponse {
        unimplemented!()
    }

    async fn activity_mark_thread_as_done(
        _state: State<Self::State>,
        _thread_id: axum::extract::Path<i64>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn activity_get_thread(
        _state: State<Self::State>,
        _thread_id: axum::extract::Path<i64>,
    ) -> types::ActivityGetThreadResponse {
        unimplemented!()
    }

    async fn activity_mark_thread_as_read(
        _state: State<Self::State>,
        _thread_id: axum::extract::Path<i64>,
    ) -> types::ActivityMarkThreadAsReadResponse {
        unimplemented!()
    }

    async fn activity_delete_thread_subscription(
        _state: State<Self::State>,
        _thread_id: axum::extract::Path<i64>,
    ) -> types::ActivityDeleteThreadSubscriptionResponse {
        unimplemented!()
    }

    async fn activity_get_thread_subscription_for_authenticated_user(
        _state: State<Self::State>,
        _thread_id: axum::extract::Path<i64>,
    ) -> types::ActivityGetThreadSubscriptionForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_set_thread_subscription(
        _state: State<Self::State>,
        _thread_id: axum::extract::Path<i64>,
        _body: types::ActivitySetThreadSubscription,
    ) -> types::ActivitySetThreadSubscriptionResponse {
        unimplemented!()
    }

    async fn meta_get_octocat(
        _state: State<Self::State>,
        _query: types::MetaGetOctocatQuery,
    ) -> types::MetaGetOctocatResponse {
        unimplemented!()
    }

    async fn orgs_list(
        _state: State<Self::State>,
        _query: types::OrgsListQuery,
    ) -> types::OrgsListResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_retention_limit_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetActionsCacheRetentionLimitForOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_actions_cache_retention_limit_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetActionsCacheRetentionLimitForOrganization,
    ) -> types::ActionsSetActionsCacheRetentionLimitForOrganizationResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_storage_limit_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetActionsCacheStorageLimitForOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_actions_cache_storage_limit_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetActionsCacheStorageLimitForOrganization,
    ) -> types::ActionsSetActionsCacheStorageLimitForOrganizationResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_ai_credit_usage_report_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingAiCreditUsageReportOrgQuery,
    ) -> types::BillingGetGithubBillingAiCreditUsageReportOrgResponse {
        unimplemented!()
    }

    async fn billing_get_all_budgets_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::BillingGetAllBudgetsOrgQuery,
    ) -> types::BillingGetAllBudgetsOrgResponse {
        unimplemented!()
    }

    async fn billing_create_organization_budget(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::BillingCreateOrganizationBudget,
    ) -> types::BillingCreateOrganizationBudgetResponse {
        unimplemented!()
    }

    async fn billing_delete_budget_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::BillingDeleteBudgetOrgPath>,
    ) -> types::BillingDeleteBudgetOrgResponse {
        unimplemented!()
    }

    async fn billing_get_budget_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::BillingGetBudgetOrgPath>,
    ) -> types::BillingGetBudgetOrgResponse {
        unimplemented!()
    }

    async fn billing_update_budget_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::BillingUpdateBudgetOrgPath>,
        _body: types::BillingUpdateBudgetOrg,
    ) -> types::BillingUpdateBudgetOrgResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_premium_request_usage_report_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingPremiumRequestUsageReportOrgQuery,
    ) -> types::BillingGetGithubBillingPremiumRequestUsageReportOrgResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_usage_report_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingUsageReportOrgQuery,
    ) -> types::BillingGetGithubBillingUsageReportOrgResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_usage_summary_report_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingUsageSummaryReportOrgQuery,
    ) -> types::BillingGetGithubBillingUsageSummaryReportOrgResponse {
        unimplemented!()
    }

    async fn orgs_delete(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsDeleteResponse {
        unimplemented!()
    }

    async fn orgs_get(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsGetResponse {
        unimplemented!()
    }

    async fn orgs_update(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsUpdate,
    ) -> types::OrgsUpdateResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_usage_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetActionsCacheUsageForOrgResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_usage_by_repo_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsGetActionsCacheUsageByRepoForOrgQuery,
    ) -> types::ActionsGetActionsCacheUsageByRepoForOrgResponse {
        unimplemented!()
    }

    async fn actions_list_hosted_runners_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListHostedRunnersForOrgQuery,
    ) -> types::ActionsListHostedRunnersForOrgResponse {
        unimplemented!()
    }

    async fn actions_create_hosted_runner_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsCreateHostedRunnerForOrg,
    ) -> types::ActionsCreateHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_list_custom_images_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsListCustomImagesForOrgStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_custom_image_from_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteCustomImageFromOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_custom_image_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetCustomImageForOrgPath>,
    ) -> Result<types::ActionsHostedRunnerCustomImage, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_custom_image_versions_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListCustomImageVersionsForOrgPath>,
    ) -> Result<types::ActionsListCustomImageVersionsForOrgStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_custom_image_version_from_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteCustomImageVersionFromOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_custom_image_version_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetCustomImageVersionForOrgPath>,
    ) -> Result<types::ActionsHostedRunnerCustomImageVersion, StatusCode> {
        unimplemented!()
    }

    async fn actions_get_hosted_runners_github_owned_images_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsGetHostedRunnersGithubOwnedImagesForOrgStatus200JsonBody, StatusCode>
    {
        unimplemented!()
    }

    async fn actions_get_hosted_runners_partner_images_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsGetHostedRunnersPartnerImagesForOrgStatus200JsonBody, StatusCode>
    {
        unimplemented!()
    }

    async fn actions_get_hosted_runners_limits_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsHostedRunnerLimits, StatusCode> {
        unimplemented!()
    }

    async fn actions_get_hosted_runners_machine_specs_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsGetHostedRunnersMachineSpecsForOrgStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_get_hosted_runners_platforms_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsGetHostedRunnersPlatformsForOrgStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteHostedRunnerForOrgPath>,
    ) -> types::ActionsDeleteHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_get_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetHostedRunnerForOrgPath>,
    ) -> types::ActionsGetHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_update_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateHostedRunnerForOrgPath>,
        _body: types::ActionsUpdateHostedRunnerForOrg,
    ) -> Result<types::ActionsHostedRunner, StatusCode> {
        unimplemented!()
    }

    async fn oidc_list_oidc_custom_property_inclusions_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OidcListOidcCustomPropertyInclusionsForOrgResponse {
        unimplemented!()
    }

    async fn oidc_create_oidc_custom_property_inclusion_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OidcCreateOidcCustomPropertyInclusionForOrg,
    ) -> types::OidcCreateOidcCustomPropertyInclusionForOrgResponse {
        unimplemented!()
    }

    async fn oidc_delete_oidc_custom_property_inclusion_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OidcDeleteOidcCustomPropertyInclusionForOrgPath>,
    ) -> types::OidcDeleteOidcCustomPropertyInclusionForOrgResponse {
        unimplemented!()
    }

    async fn oidc_get_oidc_custom_sub_template_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::OidcCustomSub, StatusCode> {
        unimplemented!()
    }

    async fn oidc_update_oidc_custom_sub_template_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OidcUpdateOidcCustomSubTemplateForOrg,
    ) -> types::OidcUpdateOidcCustomSubTemplateForOrgResponse {
        unimplemented!()
    }

    async fn actions_get_github_actions_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsOrganizationPermissions, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_github_actions_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetGithubActionsPermissionsOrganization,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_artifact_and_log_retention_settings_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetArtifactAndLogRetentionSettingsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_artifact_and_log_retention_settings_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetArtifactAndLogRetentionSettingsOrganization,
    ) -> types::ActionsSetArtifactAndLogRetentionSettingsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_get_fork_pr_contributor_approval_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetForkPrContributorApprovalPermissionsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_fork_pr_contributor_approval_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetForkPrContributorApprovalPermissionsOrganization,
    ) -> types::ActionsSetForkPrContributorApprovalPermissionsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_get_private_repo_fork_pr_workflows_settings_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetPrivateRepoForkPrWorkflowsSettingsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_private_repo_fork_pr_workflows_settings_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetPrivateRepoForkPrWorkflowsSettingsOrganization,
    ) -> types::ActionsSetPrivateRepoForkPrWorkflowsSettingsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_list_selected_repositories_enabled_github_actions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListSelectedRepositoriesEnabledGithubActionsOrganizationQuery,
    ) -> Result<
        types::ActionsListSelectedRepositoriesEnabledGithubActionsOrganizationStatus200JsonBody,
        StatusCode,
    > {
        unimplemented!()
    }

    async fn actions_set_selected_repositories_enabled_github_actions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetSelectedRepositoriesEnabledGithubActionsOrganization,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_disable_selected_repository_github_actions_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsDisableSelectedRepositoryGithubActionsOrganizationPath,
        >,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_enable_selected_repository_github_actions_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsEnableSelectedRepositoryGithubActionsOrganizationPath,
        >,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_allowed_actions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::SelectedActions, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_allowed_actions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetAllowedActionsOrganization,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_self_hosted_runners_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsGetSelfHostedRunnersPermissionsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_self_hosted_runners_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetSelfHostedRunnersPermissionsOrganization,
    ) -> types::ActionsSetSelfHostedRunnersPermissionsOrganizationResponse {
        unimplemented!()
    }

    async fn actions_list_selected_repositories_self_hosted_runners_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListSelectedRepositoriesSelfHostedRunnersOrganizationQuery,
    ) -> types::ActionsListSelectedRepositoriesSelfHostedRunnersOrganizationResponse {
        unimplemented!()
    }

    async fn actions_set_selected_repositories_self_hosted_runners_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetSelectedRepositoriesSelfHostedRunnersOrganization,
    ) -> types::ActionsSetSelectedRepositoriesSelfHostedRunnersOrganizationResponse {
        unimplemented!()
    }

    async fn actions_disable_selected_repository_self_hosted_runners_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsDisableSelectedRepositorySelfHostedRunnersOrganizationPath,
        >,
    ) -> types::ActionsDisableSelectedRepositorySelfHostedRunnersOrganizationResponse {
        unimplemented!()
    }

    async fn actions_enable_selected_repository_self_hosted_runners_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsEnableSelectedRepositorySelfHostedRunnersOrganizationPath,
        >,
    ) -> types::ActionsEnableSelectedRepositorySelfHostedRunnersOrganizationResponse {
        unimplemented!()
    }

    async fn actions_get_github_actions_default_workflow_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsGetDefaultWorkflowPermissions, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_github_actions_default_workflow_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsSetGithubActionsDefaultWorkflowPermissionsOrganization,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_org_actions_policies(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsGetOrgActionsPoliciesQuery,
    ) -> types::ActionsGetOrgActionsPoliciesResponse {
        unimplemented!()
    }

    async fn actions_create_org_actions_policy(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsCreateOrgActionsPolicy,
    ) -> types::ActionsCreateOrgActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_delete_org_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteOrgActionsPolicyPath>,
    ) -> types::ActionsDeleteOrgActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_get_org_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetOrgActionsPolicyPath>,
    ) -> types::ActionsGetOrgActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_update_org_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateOrgActionsPolicyPath>,
        _body: types::ActionsUpdateOrgActionsPolicy,
    ) -> types::ActionsUpdateOrgActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_list_self_hosted_runner_groups_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListSelfHostedRunnerGroupsForOrgQuery,
    ) -> Result<types::ActionsListSelfHostedRunnerGroupsForOrgStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_create_self_hosted_runner_group_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsCreateSelfHostedRunnerGroupForOrg,
    ) -> types::ActionsCreateSelfHostedRunnerGroupForOrgResponse {
        unimplemented!()
    }

    async fn actions_delete_self_hosted_runner_group_from_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteSelfHostedRunnerGroupFromOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_self_hosted_runner_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetSelfHostedRunnerGroupForOrgPath>,
    ) -> Result<types::RunnerGroupsOrg, StatusCode> {
        unimplemented!()
    }

    async fn actions_update_self_hosted_runner_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateSelfHostedRunnerGroupForOrgPath>,
        _body: types::ActionsUpdateSelfHostedRunnerGroupForOrg,
    ) -> Result<types::RunnerGroupsOrg, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_github_hosted_runners_in_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListGithubHostedRunnersInGroupForOrgPath>,
        _query: types::ActionsListGithubHostedRunnersInGroupForOrgQuery,
    ) -> types::ActionsListGithubHostedRunnersInGroupForOrgResponse {
        unimplemented!()
    }

    async fn actions_list_repo_access_to_self_hosted_runner_group_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRepoAccessToSelfHostedRunnerGroupInOrgPath>,
        _query: types::ActionsListRepoAccessToSelfHostedRunnerGroupInOrgQuery,
    ) -> Result<types::ActionsListRepoAccessToSelfHostedRunnerGroupInOrgStatus200JsonBody, StatusCode>
    {
        unimplemented!()
    }

    async fn actions_set_repo_access_to_self_hosted_runner_group_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetRepoAccessToSelfHostedRunnerGroupInOrgPath>,
        _body: types::ActionsSetRepoAccessToSelfHostedRunnerGroupInOrg,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_remove_repo_access_to_self_hosted_runner_group_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsRemoveRepoAccessToSelfHostedRunnerGroupInOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_add_repo_access_to_self_hosted_runner_group_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsAddRepoAccessToSelfHostedRunnerGroupInOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_self_hosted_runners_in_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListSelfHostedRunnersInGroupForOrgPath>,
        _query: types::ActionsListSelfHostedRunnersInGroupForOrgQuery,
    ) -> types::ActionsListSelfHostedRunnersInGroupForOrgResponse {
        unimplemented!()
    }

    async fn actions_set_self_hosted_runners_in_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetSelfHostedRunnersInGroupForOrgPath>,
        _body: types::ActionsSetSelfHostedRunnersInGroupForOrg,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_remove_self_hosted_runner_from_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsRemoveSelfHostedRunnerFromGroupForOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_add_self_hosted_runner_to_group_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsAddSelfHostedRunnerToGroupForOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_self_hosted_runners_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListSelfHostedRunnersForOrgQuery,
    ) -> types::ActionsListSelfHostedRunnersForOrgResponse {
        unimplemented!()
    }

    async fn actions_get_runner_version_deprecation_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRunnerVersionDeprecationForOrgPath>,
    ) -> Result<types::ActionsGetRunnerVersionDeprecationForOrgStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_runner_applications_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsListRunnerApplicationsForOrgBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_generate_runner_jitconfig_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsGenerateRunnerJitconfigForOrg,
    ) -> types::ActionsGenerateRunnerJitconfigForOrgResponse {
        unimplemented!()
    }

    async fn actions_create_registration_token_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsCreateRegistrationTokenForOrgResponse {
        unimplemented!()
    }

    async fn actions_create_remove_token_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::ActionsCreateRemoveTokenForOrgResponse {
        unimplemented!()
    }

    async fn actions_delete_self_hosted_runner_from_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteSelfHostedRunnerFromOrgPath>,
    ) -> types::ActionsDeleteSelfHostedRunnerFromOrgResponse {
        unimplemented!()
    }

    async fn actions_get_self_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetSelfHostedRunnerForOrgPath>,
    ) -> Result<types::Runner, StatusCode> {
        unimplemented!()
    }

    async fn actions_remove_all_custom_labels_from_self_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsRemoveAllCustomLabelsFromSelfHostedRunnerForOrgPath,
        >,
    ) -> types::ActionsRemoveAllCustomLabelsFromSelfHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_list_labels_for_self_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListLabelsForSelfHostedRunnerForOrgPath>,
    ) -> types::ActionsListLabelsForSelfHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_add_custom_labels_to_self_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsAddCustomLabelsToSelfHostedRunnerForOrgPath>,
        _body: types::ActionsAddCustomLabelsToSelfHostedRunnerForOrg,
    ) -> types::ActionsAddCustomLabelsToSelfHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_set_custom_labels_for_self_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetCustomLabelsForSelfHostedRunnerForOrgPath>,
        _body: types::ActionsSetCustomLabelsForSelfHostedRunnerForOrg,
    ) -> types::ActionsSetCustomLabelsForSelfHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_remove_custom_label_from_self_hosted_runner_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsRemoveCustomLabelFromSelfHostedRunnerForOrgPath>,
    ) -> types::ActionsRemoveCustomLabelFromSelfHostedRunnerForOrgResponse {
        unimplemented!()
    }

    async fn actions_list_org_secrets(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListOrgSecretsQuery,
    ) -> types::ActionsListOrgSecretsResponse {
        unimplemented!()
    }

    async fn actions_get_org_public_key(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetOrgSecretPath>,
    ) -> Result<types::OrganizationActionsSecret, StatusCode> {
        unimplemented!()
    }

    async fn actions_create_or_update_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateOrUpdateOrgSecretPath>,
        _body: types::ActionsCreateOrUpdateOrgSecret,
    ) -> types::ActionsCreateOrUpdateOrgSecretResponse {
        unimplemented!()
    }

    async fn actions_list_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListSelectedReposForOrgSecretPath>,
        _query: types::ActionsListSelectedReposForOrgSecretQuery,
    ) -> Result<types::ActionsListSelectedReposForOrgSecretStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetSelectedReposForOrgSecretPath>,
        _body: types::ActionsSetSelectedReposForOrgSecret,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_remove_selected_repo_from_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsRemoveSelectedRepoFromOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_add_selected_repo_to_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsAddSelectedRepoToOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_org_variables(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActionsListOrgVariablesQuery,
    ) -> types::ActionsListOrgVariablesResponse {
        unimplemented!()
    }

    async fn actions_create_org_variable(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ActionsCreateOrgVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteOrgVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetOrgVariablePath>,
    ) -> Result<types::OrganizationActionsVariable, StatusCode> {
        unimplemented!()
    }

    async fn actions_update_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateOrgVariablePath>,
        _body: types::ActionsUpdateOrgVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_selected_repos_for_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListSelectedReposForOrgVariablePath>,
        _query: types::ActionsListSelectedReposForOrgVariableQuery,
    ) -> Result<types::ActionsListSelectedReposForOrgVariableStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_selected_repos_for_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetSelectedReposForOrgVariablePath>,
        _body: types::ActionsSetSelectedReposForOrgVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_remove_selected_repo_from_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsRemoveSelectedRepoFromOrgVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_add_selected_repo_to_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsAddSelectedRepoToOrgVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_list_org_secrets(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::AgentsListOrgSecretsQuery,
    ) -> types::AgentsListOrgSecretsResponse {
        unimplemented!()
    }

    async fn agents_get_org_public_key(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ActionsPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn agents_delete_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsDeleteOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_get_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsGetOrgSecretPath>,
    ) -> Result<types::OrganizationActionsSecret, StatusCode> {
        unimplemented!()
    }

    async fn agents_create_or_update_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsCreateOrUpdateOrgSecretPath>,
        _body: types::AgentsCreateOrUpdateOrgSecret,
    ) -> types::AgentsCreateOrUpdateOrgSecretResponse {
        unimplemented!()
    }

    async fn agents_list_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsListSelectedReposForOrgSecretPath>,
        _query: types::AgentsListSelectedReposForOrgSecretQuery,
    ) -> Result<types::AgentsListSelectedReposForOrgSecretStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn agents_set_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsSetSelectedReposForOrgSecretPath>,
        _body: types::AgentsSetSelectedReposForOrgSecret,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_remove_selected_repo_from_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsRemoveSelectedRepoFromOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_add_selected_repo_to_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsAddSelectedRepoToOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_list_org_variables(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::AgentsListOrgVariablesQuery,
    ) -> types::AgentsListOrgVariablesResponse {
        unimplemented!()
    }

    async fn agents_create_org_variable(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::AgentsCreateOrgVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_delete_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsDeleteOrgVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_get_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsGetOrgVariablePath>,
    ) -> Result<types::OrganizationActionsVariable, StatusCode> {
        unimplemented!()
    }

    async fn agents_update_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsUpdateOrgVariablePath>,
        _body: types::AgentsUpdateOrgVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_list_selected_repos_for_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsListSelectedReposForOrgVariablePath>,
        _query: types::AgentsListSelectedReposForOrgVariableQuery,
    ) -> Result<types::AgentsListSelectedReposForOrgVariableStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn agents_set_selected_repos_for_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsSetSelectedReposForOrgVariablePath>,
        _body: types::AgentsSetSelectedReposForOrgVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_remove_selected_repo_from_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsRemoveSelectedRepoFromOrgVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_add_selected_repo_to_org_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsAddSelectedRepoToOrgVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_create_artifact_deployment_record(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCreateArtifactDeploymentRecord,
    ) -> types::OrgsCreateArtifactDeploymentRecordResponse {
        unimplemented!()
    }

    async fn orgs_set_cluster_deployment_records(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsSetClusterDeploymentRecordsPath>,
        _body: types::OrgsSetClusterDeploymentRecords,
    ) -> types::OrgsSetClusterDeploymentRecordsResponse {
        unimplemented!()
    }

    async fn orgs_create_cluster_deployment_records_job(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsCreateClusterDeploymentRecordsJobPath>,
        _body: types::OrgsCreateClusterDeploymentRecordsJob,
    ) -> types::OrgsCreateClusterDeploymentRecordsJobResponse {
        unimplemented!()
    }

    async fn orgs_get_cluster_deployment_records_job(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetClusterDeploymentRecordsJobPath>,
    ) -> types::OrgsGetClusterDeploymentRecordsJobResponse {
        unimplemented!()
    }

    async fn orgs_create_artifact_storage_record(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCreateArtifactStorageRecord,
    ) -> types::OrgsCreateArtifactStorageRecordResponse {
        unimplemented!()
    }

    async fn orgs_list_artifact_deployment_records(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListArtifactDeploymentRecordsPath>,
    ) -> Result<types::OrgsListArtifactDeploymentRecordsStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_list_artifact_storage_records(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListArtifactStorageRecordsPath>,
    ) -> Result<types::OrgsListArtifactStorageRecordsStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_list_attestations_bulk(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListAttestationsBulkQuery,
        _body: types::OrgsListAttestationsBulk,
    ) -> Result<types::OrgsListAttestationsBulkStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_delete_attestations_bulk(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsDeleteAttestationsBulk,
    ) -> types::OrgsDeleteAttestationsBulkResponse {
        unimplemented!()
    }

    async fn orgs_delete_attestations_by_subject_digest(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsDeleteAttestationsBySubjectDigestPath>,
    ) -> types::OrgsDeleteAttestationsBySubjectDigestResponse {
        unimplemented!()
    }

    async fn orgs_list_attestation_repositories(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListAttestationRepositoriesQuery,
    ) -> Result<types::OrgsListAttestationRepositoriesBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_delete_attestations_by_id(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsDeleteAttestationsByIdPath>,
    ) -> types::OrgsDeleteAttestationsByIdResponse {
        unimplemented!()
    }

    async fn orgs_list_attestations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListAttestationsPath>,
        _query: types::OrgsListAttestationsQuery,
    ) -> Result<types::OrgsListAttestationsStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_list_blocked_users(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListBlockedUsersQuery,
    ) -> Result<types::OrgsListBlockedUsersBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_unblock_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsUnblockUserPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_check_blocked_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsCheckBlockedUserPath>,
    ) -> types::OrgsCheckBlockedUserResponse {
        unimplemented!()
    }

    async fn orgs_block_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsBlockUserPath>,
    ) -> types::OrgsBlockUserResponse {
        unimplemented!()
    }

    async fn campaigns_list_org_campaigns(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CampaignsListOrgCampaignsQuery,
    ) -> types::CampaignsListOrgCampaignsResponse {
        unimplemented!()
    }

    async fn campaigns_create_campaign(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CampaignsCreateCampaign,
    ) -> types::CampaignsCreateCampaignResponse {
        unimplemented!()
    }

    async fn campaigns_delete_campaign(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CampaignsDeleteCampaignPath>,
    ) -> types::CampaignsDeleteCampaignResponse {
        unimplemented!()
    }

    async fn campaigns_get_campaign_summary(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CampaignsGetCampaignSummaryPath>,
    ) -> types::CampaignsGetCampaignSummaryResponse {
        unimplemented!()
    }

    async fn campaigns_update_campaign(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CampaignsUpdateCampaignPath>,
        _body: types::CampaignsUpdateCampaign,
    ) -> types::CampaignsUpdateCampaignResponse {
        unimplemented!()
    }

    async fn code_scanning_get_ai_scan_enablement_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CodeScanningGetAiScanEnablementForOrgResponse {
        unimplemented!()
    }

    async fn code_scanning_update_ai_scan_enablement_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CodeScanningUpdateAiScanEnablementForOrg,
    ) -> types::CodeScanningUpdateAiScanEnablementForOrgResponse {
        unimplemented!()
    }

    async fn code_scanning_list_alerts_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CodeScanningListAlertsForOrgQuery,
    ) -> types::CodeScanningListAlertsForOrgResponse {
        unimplemented!()
    }

    async fn code_security_get_configurations_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CodeSecurityGetConfigurationsForOrgQuery,
    ) -> types::CodeSecurityGetConfigurationsForOrgResponse {
        unimplemented!()
    }

    async fn code_security_create_configuration(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CodeSecurityCreateConfiguration,
    ) -> types::CodeSecurityCreateConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_get_default_configurations(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CodeSecurityGetDefaultConfigurationsResponse {
        unimplemented!()
    }

    async fn code_security_detach_configuration(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CodeSecurityDetachConfiguration,
    ) -> types::CodeSecurityDetachConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_delete_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityDeleteConfigurationPath>,
    ) -> types::CodeSecurityDeleteConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_get_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityGetConfigurationPath>,
    ) -> types::CodeSecurityGetConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_update_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityUpdateConfigurationPath>,
        _body: types::CodeSecurityUpdateConfiguration,
    ) -> types::CodeSecurityUpdateConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_attach_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityAttachConfigurationPath>,
        _body: types::CodeSecurityAttachConfiguration,
    ) -> types::CodeSecurityAttachConfigurationResponse {
        unimplemented!()
    }

    async fn code_security_set_configuration_as_default(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecuritySetConfigurationAsDefaultPath>,
        _body: types::CodeSecuritySetConfigurationAsDefault,
    ) -> types::CodeSecuritySetConfigurationAsDefaultResponse {
        unimplemented!()
    }

    async fn code_security_get_repositories_for_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityGetRepositoriesForConfigurationPath>,
        _query: types::CodeSecurityGetRepositoriesForConfigurationQuery,
    ) -> types::CodeSecurityGetRepositoriesForConfigurationResponse {
        unimplemented!()
    }

    async fn codespaces_list_in_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CodespacesListInOrganizationQuery,
    ) -> types::CodespacesListInOrganizationResponse {
        unimplemented!()
    }

    async fn codespaces_set_codespaces_access(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CodespacesSetCodespacesAccess,
    ) -> types::CodespacesSetCodespacesAccessResponse {
        unimplemented!()
    }

    async fn codespaces_delete_codespaces_access_users(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CodespacesDeleteCodespacesAccessUsers,
    ) -> types::CodespacesDeleteCodespacesAccessUsersResponse {
        unimplemented!()
    }

    async fn codespaces_set_codespaces_access_users(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CodespacesSetCodespacesAccessUsers,
    ) -> types::CodespacesSetCodespacesAccessUsersResponse {
        unimplemented!()
    }

    async fn codespaces_list_org_secrets(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CodespacesListOrgSecretsQuery,
    ) -> types::CodespacesListOrgSecretsResponse {
        unimplemented!()
    }

    async fn codespaces_get_org_public_key(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::CodespacesPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn codespaces_delete_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesDeleteOrgSecretPath>,
    ) -> types::CodespacesDeleteOrgSecretResponse {
        unimplemented!()
    }

    async fn codespaces_get_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesGetOrgSecretPath>,
    ) -> types::CodespacesGetOrgSecretResponse {
        unimplemented!()
    }

    async fn codespaces_create_or_update_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesCreateOrUpdateOrgSecretPath>,
        _body: types::CodespacesCreateOrUpdateOrgSecret,
    ) -> types::CodespacesCreateOrUpdateOrgSecretResponse {
        unimplemented!()
    }

    async fn codespaces_list_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesListSelectedReposForOrgSecretPath>,
        _query: types::CodespacesListSelectedReposForOrgSecretQuery,
    ) -> types::CodespacesListSelectedReposForOrgSecretResponse {
        unimplemented!()
    }

    async fn codespaces_set_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesSetSelectedReposForOrgSecretPath>,
        _body: types::CodespacesSetSelectedReposForOrgSecret,
    ) -> types::CodespacesSetSelectedReposForOrgSecretResponse {
        unimplemented!()
    }

    async fn codespaces_remove_selected_repo_from_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesRemoveSelectedRepoFromOrgSecretPath>,
    ) -> types::CodespacesRemoveSelectedRepoFromOrgSecretResponse {
        unimplemented!()
    }

    async fn codespaces_add_selected_repo_to_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesAddSelectedRepoToOrgSecretPath>,
    ) -> types::CodespacesAddSelectedRepoToOrgSecretResponse {
        unimplemented!()
    }

    async fn copilot_spaces_list_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotSpacesListForOrgQuery,
    ) -> types::CopilotSpacesListForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_create_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotSpacesCreateForOrg,
    ) -> types::CopilotSpacesCreateForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_delete_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesDeleteForOrgPath>,
    ) -> types::CopilotSpacesDeleteForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_get_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesGetForOrgPath>,
    ) -> types::CopilotSpacesGetForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_update_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesUpdateForOrgPath>,
        _body: types::CopilotSpacesUpdateForOrg,
    ) -> types::CopilotSpacesUpdateForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_list_collaborators_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesListCollaboratorsForOrgPath>,
    ) -> types::CopilotSpacesListCollaboratorsForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_add_collaborator_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesAddCollaboratorForOrgPath>,
        _body: types::CopilotSpacesAddCollaboratorForOrg,
    ) -> types::CopilotSpacesAddCollaboratorForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_remove_collaborator_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesRemoveCollaboratorForOrgPath>,
    ) -> types::CopilotSpacesRemoveCollaboratorForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_update_collaborator_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesUpdateCollaboratorForOrgPath>,
        _body: types::CopilotSpacesUpdateCollaboratorForOrg,
    ) -> types::CopilotSpacesUpdateCollaboratorForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_list_resources_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesListResourcesForOrgPath>,
    ) -> types::CopilotSpacesListResourcesForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_create_resource_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesCreateResourceForOrgPath>,
        _body: types::CopilotSpacesCreateResourceForOrg,
    ) -> types::CopilotSpacesCreateResourceForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_delete_resource_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesDeleteResourceForOrgPath>,
    ) -> types::CopilotSpacesDeleteResourceForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_get_resource_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesGetResourceForOrgPath>,
    ) -> types::CopilotSpacesGetResourceForOrgResponse {
        unimplemented!()
    }

    async fn copilot_spaces_update_resource_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesUpdateResourceForOrgPath>,
        _body: types::CopilotSpacesUpdateResourceForOrg,
    ) -> types::CopilotSpacesUpdateResourceForOrgResponse {
        unimplemented!()
    }

    async fn copilot_get_copilot_organization_details(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotGetCopilotOrganizationDetailsResponse {
        unimplemented!()
    }

    async fn copilot_list_copilot_seats(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotListCopilotSeatsQuery,
    ) -> types::CopilotListCopilotSeatsResponse {
        unimplemented!()
    }

    async fn copilot_cancel_copilot_seat_assignment_for_teams(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotCancelCopilotSeatAssignmentForTeams,
    ) -> types::CopilotCancelCopilotSeatAssignmentForTeamsResponse {
        unimplemented!()
    }

    async fn copilot_add_copilot_seats_for_teams(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotAddCopilotSeatsForTeams,
    ) -> types::CopilotAddCopilotSeatsForTeamsResponse {
        unimplemented!()
    }

    async fn copilot_cancel_copilot_seat_assignment_for_users(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotCancelCopilotSeatAssignmentForUsers,
    ) -> types::CopilotCancelCopilotSeatAssignmentForUsersResponse {
        unimplemented!()
    }

    async fn copilot_add_copilot_seats_for_users(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotAddCopilotSeatsForUsers,
    ) -> types::CopilotAddCopilotSeatsForUsersResponse {
        unimplemented!()
    }

    async fn copilot_get_organization_code_review_runner(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotGetOrganizationCodeReviewRunnerResponse {
        unimplemented!()
    }

    async fn copilot_set_organization_code_review_runner(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotSetOrganizationCodeReviewRunner,
    ) -> types::CopilotSetOrganizationCodeReviewRunnerResponse {
        unimplemented!()
    }

    async fn copilot_get_organization_code_review_settings(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotGetOrganizationCodeReviewSettingsResponse {
        unimplemented!()
    }

    async fn copilot_update_organization_code_review_settings(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotUpdateOrganizationCodeReviewSettings,
    ) -> types::CopilotUpdateOrganizationCodeReviewSettingsResponse {
        unimplemented!()
    }

    async fn copilot_get_copilot_coding_agent_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotGetCopilotCodingAgentPermissionsOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_set_copilot_coding_agent_permissions_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotSetCopilotCodingAgentPermissionsOrganization,
    ) -> types::CopilotSetCopilotCodingAgentPermissionsOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_list_copilot_coding_agent_selected_repositories_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotListCopilotCodingAgentSelectedRepositoriesForOrganizationQuery,
    ) -> types::CopilotListCopilotCodingAgentSelectedRepositoriesForOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_set_copilot_coding_agent_selected_repositories_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotSetCopilotCodingAgentSelectedRepositoriesForOrganization,
    ) -> types::CopilotSetCopilotCodingAgentSelectedRepositoriesForOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_disable_copilot_coding_agent_for_repository_in_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::CopilotDisableCopilotCodingAgentForRepositoryInOrganizationPath,
        >,
    ) -> types::CopilotDisableCopilotCodingAgentForRepositoryInOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_enable_copilot_coding_agent_for_repository_in_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::CopilotEnableCopilotCodingAgentForRepositoryInOrganizationPath,
        >,
    ) -> types::CopilotEnableCopilotCodingAgentForRepositoryInOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_copilot_content_exclusion_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotCopilotContentExclusionForOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_set_copilot_content_exclusion_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotSetCopilotContentExclusionForOrganization,
    ) -> types::CopilotSetCopilotContentExclusionForOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_copilot_organization_one_day_usage_metrics(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotCopilotOrganizationOneDayUsageMetricsQuery,
    ) -> types::CopilotCopilotOrganizationOneDayUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_copilot_organization_usage_metrics(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotCopilotOrganizationUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_copilot_organization_repos_one_day_report(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotCopilotOrganizationReposOneDayReportQuery,
    ) -> types::CopilotCopilotOrganizationReposOneDayReportResponse {
        unimplemented!()
    }

    async fn copilot_copilot_organization_user_teams_one_day_report(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotCopilotOrganizationUserTeamsOneDayReportQuery,
    ) -> types::CopilotCopilotOrganizationUserTeamsOneDayReportResponse {
        unimplemented!()
    }

    async fn copilot_copilot_organization_users_one_day_usage_metrics(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::CopilotCopilotOrganizationUsersOneDayUsageMetricsQuery,
    ) -> types::CopilotCopilotOrganizationUsersOneDayUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_copilot_organization_users_usage_metrics(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotCopilotOrganizationUsersUsageMetricsResponse {
        unimplemented!()
    }

    async fn copilot_get_organization_code_review_policy(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::CopilotGetOrganizationCodeReviewPolicyResponse {
        unimplemented!()
    }

    async fn copilot_set_organization_code_review_policy(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::CopilotSetOrganizationCodeReviewPolicy,
    ) -> types::CopilotSetOrganizationCodeReviewPolicyResponse {
        unimplemented!()
    }

    async fn dependabot_list_alerts_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::DependabotListAlertsForOrgQuery,
    ) -> types::DependabotListAlertsForOrgResponse {
        unimplemented!()
    }

    async fn dependabot_repository_access_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::DependabotRepositoryAccessForOrgQuery,
    ) -> types::DependabotRepositoryAccessForOrgResponse {
        unimplemented!()
    }

    async fn dependabot_update_repository_access_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::DependabotUpdateRepositoryAccessForOrg,
    ) -> types::DependabotUpdateRepositoryAccessForOrgResponse {
        unimplemented!()
    }

    async fn dependabot_set_repository_access_default_level(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::DependabotSetRepositoryAccessDefaultLevel,
    ) -> types::DependabotSetRepositoryAccessDefaultLevelResponse {
        unimplemented!()
    }

    async fn dependabot_list_org_secrets(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::DependabotListOrgSecretsQuery,
    ) -> types::DependabotListOrgSecretsResponse {
        unimplemented!()
    }

    async fn dependabot_get_org_public_key(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::DependabotPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn dependabot_delete_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotDeleteOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn dependabot_get_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotGetOrgSecretPath>,
    ) -> Result<types::OrganizationDependabotSecret, StatusCode> {
        unimplemented!()
    }

    async fn dependabot_create_or_update_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotCreateOrUpdateOrgSecretPath>,
        _body: types::DependabotCreateOrUpdateOrgSecret,
    ) -> types::DependabotCreateOrUpdateOrgSecretResponse {
        unimplemented!()
    }

    async fn dependabot_list_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotListSelectedReposForOrgSecretPath>,
        _query: types::DependabotListSelectedReposForOrgSecretQuery,
    ) -> Result<types::DependabotListSelectedReposForOrgSecretStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn dependabot_set_selected_repos_for_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotSetSelectedReposForOrgSecretPath>,
        _body: types::DependabotSetSelectedReposForOrgSecret,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn dependabot_remove_selected_repo_from_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotRemoveSelectedRepoFromOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn dependabot_add_selected_repo_to_org_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotAddSelectedRepoToOrgSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn packages_list_docker_migration_conflicting_packages_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::PackagesListDockerMigrationConflictingPackagesForOrganizationResponse {
        unimplemented!()
    }

    async fn activity_list_public_org_events(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ActivityListPublicOrgEventsQuery,
    ) -> Result<types::ActivityListPublicOrgEventsBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_list_failed_invitations(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListFailedInvitationsQuery,
    ) -> types::OrgsListFailedInvitationsResponse {
        unimplemented!()
    }

    async fn orgs_list_webhooks(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListWebhooksQuery,
    ) -> types::OrgsListWebhooksResponse {
        unimplemented!()
    }

    async fn orgs_create_webhook(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCreateWebhook,
    ) -> types::OrgsCreateWebhookResponse {
        unimplemented!()
    }

    async fn orgs_delete_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsDeleteWebhookPath>,
    ) -> types::OrgsDeleteWebhookResponse {
        unimplemented!()
    }

    async fn orgs_get_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetWebhookPath>,
    ) -> types::OrgsGetWebhookResponse {
        unimplemented!()
    }

    async fn orgs_update_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsUpdateWebhookPath>,
        _body: types::OrgsUpdateWebhook,
    ) -> types::OrgsUpdateWebhookResponse {
        unimplemented!()
    }

    async fn orgs_get_webhook_config_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetWebhookConfigForOrgPath>,
    ) -> Result<types::WebhookConfig, StatusCode> {
        unimplemented!()
    }

    async fn orgs_update_webhook_config_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsUpdateWebhookConfigForOrgPath>,
        _body: types::OrgsUpdateWebhookConfigForOrg,
    ) -> Result<types::WebhookConfig, StatusCode> {
        unimplemented!()
    }

    async fn orgs_list_webhook_deliveries(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListWebhookDeliveriesPath>,
        _query: types::OrgsListWebhookDeliveriesQuery,
    ) -> types::OrgsListWebhookDeliveriesResponse {
        unimplemented!()
    }

    async fn orgs_get_webhook_delivery(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetWebhookDeliveryPath>,
    ) -> types::OrgsGetWebhookDeliveryResponse {
        unimplemented!()
    }

    async fn orgs_redeliver_webhook_delivery(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRedeliverWebhookDeliveryPath>,
    ) -> types::OrgsRedeliverWebhookDeliveryResponse {
        unimplemented!()
    }

    async fn orgs_ping_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsPingWebhookPath>,
    ) -> types::OrgsPingWebhookResponse {
        unimplemented!()
    }

    async fn api_insights_get_route_stats_by_actor(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ApiInsightsGetRouteStatsByActorPath>,
        _query: types::ApiInsightsGetRouteStatsByActorQuery,
    ) -> Result<types::ApiInsightsRouteStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_subject_stats(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ApiInsightsGetSubjectStatsQuery,
    ) -> Result<types::ApiInsightsSubjectStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_summary_stats(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ApiInsightsGetSummaryStatsQuery,
    ) -> Result<types::ApiInsightsSummaryStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_summary_stats_by_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ApiInsightsGetSummaryStatsByUserPath>,
        _query: types::ApiInsightsGetSummaryStatsByUserQuery,
    ) -> Result<types::ApiInsightsSummaryStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_summary_stats_by_actor(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ApiInsightsGetSummaryStatsByActorPath>,
        _query: types::ApiInsightsGetSummaryStatsByActorQuery,
    ) -> Result<types::ApiInsightsSummaryStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_time_stats(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ApiInsightsGetTimeStatsQuery,
    ) -> Result<types::ApiInsightsTimeStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_time_stats_by_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ApiInsightsGetTimeStatsByUserPath>,
        _query: types::ApiInsightsGetTimeStatsByUserQuery,
    ) -> Result<types::ApiInsightsTimeStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_time_stats_by_actor(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ApiInsightsGetTimeStatsByActorPath>,
        _query: types::ApiInsightsGetTimeStatsByActorQuery,
    ) -> Result<types::ApiInsightsTimeStats, StatusCode> {
        unimplemented!()
    }

    async fn api_insights_get_user_stats(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ApiInsightsGetUserStatsPath>,
        _query: types::ApiInsightsGetUserStatsQuery,
    ) -> Result<types::ApiInsightsUserStats, StatusCode> {
        unimplemented!()
    }

    async fn apps_get_org_installation(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::Installation, StatusCode> {
        unimplemented!()
    }

    async fn orgs_list_app_installations(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListAppInstallationsQuery,
    ) -> types::OrgsListAppInstallationsResponse {
        unimplemented!()
    }

    async fn interactions_remove_restrictions_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn interactions_get_restrictions_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::InteractionsGetRestrictionsForOrgBody, StatusCode> {
        unimplemented!()
    }

    async fn interactions_set_restrictions_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::InteractionsSetRestrictionsForOrg,
    ) -> types::InteractionsSetRestrictionsForOrgResponse {
        unimplemented!()
    }

    async fn interactions_get_pull_request_creation_cap_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::InteractionsGetPullRequestCreationCapForOrgResponse {
        unimplemented!()
    }

    async fn interactions_update_pull_request_creation_cap_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::InteractionsUpdatePullRequestCreationCapForOrg,
    ) -> types::InteractionsUpdatePullRequestCreationCapForOrgResponse {
        unimplemented!()
    }

    async fn orgs_list_pending_invitations(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListPendingInvitationsQuery,
    ) -> types::OrgsListPendingInvitationsResponse {
        unimplemented!()
    }

    async fn orgs_create_invitation(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCreateInvitation,
    ) -> types::OrgsCreateInvitationResponse {
        unimplemented!()
    }

    async fn orgs_cancel_invitation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsCancelInvitationPath>,
    ) -> types::OrgsCancelInvitationResponse {
        unimplemented!()
    }

    async fn orgs_list_invitation_teams(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListInvitationTeamsPath>,
        _query: types::OrgsListInvitationTeamsQuery,
    ) -> types::OrgsListInvitationTeamsResponse {
        unimplemented!()
    }

    async fn orgs_list_issue_fields(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsListIssueFieldsResponse {
        unimplemented!()
    }

    async fn orgs_create_issue_field(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCreateIssueField,
    ) -> types::OrgsCreateIssueFieldResponse {
        unimplemented!()
    }

    async fn orgs_delete_issue_field(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsDeleteIssueFieldPath>,
    ) -> types::OrgsDeleteIssueFieldResponse {
        unimplemented!()
    }

    async fn orgs_update_issue_field(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsUpdateIssueFieldPath>,
        _body: types::OrgsUpdateIssueField,
    ) -> types::OrgsUpdateIssueFieldResponse {
        unimplemented!()
    }

    async fn orgs_list_issue_types(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsListIssueTypesResponse {
        unimplemented!()
    }

    async fn orgs_create_issue_type(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCreateIssueType,
    ) -> types::OrgsCreateIssueTypeResponse {
        unimplemented!()
    }

    async fn orgs_delete_issue_type(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsDeleteIssueTypePath>,
    ) -> types::OrgsDeleteIssueTypeResponse {
        unimplemented!()
    }

    async fn orgs_update_issue_type(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsUpdateIssueTypePath>,
        _body: types::OrgsUpdateIssueType,
    ) -> types::OrgsUpdateIssueTypeResponse {
        unimplemented!()
    }

    async fn issues_list_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::IssuesListForOrgQuery,
    ) -> types::IssuesListForOrgResponse {
        unimplemented!()
    }

    async fn orgs_list_members(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListMembersQuery,
    ) -> types::OrgsListMembersResponse {
        unimplemented!()
    }

    async fn orgs_remove_member(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRemoveMemberPath>,
    ) -> types::OrgsRemoveMemberResponse {
        unimplemented!()
    }

    async fn orgs_check_membership_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsCheckMembershipForUserPath>,
    ) -> types::OrgsCheckMembershipForUserResponse {
        unimplemented!()
    }

    async fn codespaces_get_codespaces_for_user_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesGetCodespacesForUserInOrgPath>,
        _query: types::CodespacesGetCodespacesForUserInOrgQuery,
    ) -> types::CodespacesGetCodespacesForUserInOrgResponse {
        unimplemented!()
    }

    async fn codespaces_delete_from_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesDeleteFromOrganizationPath>,
    ) -> types::CodespacesDeleteFromOrganizationResponse {
        unimplemented!()
    }

    async fn codespaces_stop_in_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesStopInOrganizationPath>,
    ) -> types::CodespacesStopInOrganizationResponse {
        unimplemented!()
    }

    async fn copilot_get_copilot_seat_details_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotGetCopilotSeatDetailsForUserPath>,
    ) -> types::CopilotGetCopilotSeatDetailsForUserResponse {
        unimplemented!()
    }

    async fn orgs_remove_membership_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRemoveMembershipForUserPath>,
    ) -> types::OrgsRemoveMembershipForUserResponse {
        unimplemented!()
    }

    async fn orgs_get_membership_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetMembershipForUserPath>,
    ) -> types::OrgsGetMembershipForUserResponse {
        unimplemented!()
    }

    async fn orgs_set_membership_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsSetMembershipForUserPath>,
        _body: types::OrgsSetMembershipForUser,
    ) -> types::OrgsSetMembershipForUserResponse {
        unimplemented!()
    }

    async fn migrations_list_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::MigrationsListForOrgQuery,
    ) -> types::MigrationsListForOrgResponse {
        unimplemented!()
    }

    async fn migrations_start_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::MigrationsStartForOrg,
    ) -> types::MigrationsStartForOrgResponse {
        unimplemented!()
    }

    async fn migrations_get_status_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsGetStatusForOrgPath>,
        _query: types::MigrationsGetStatusForOrgQuery,
    ) -> types::MigrationsGetStatusForOrgResponse {
        unimplemented!()
    }

    async fn migrations_delete_archive_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsDeleteArchiveForOrgPath>,
    ) -> types::MigrationsDeleteArchiveForOrgResponse {
        unimplemented!()
    }

    async fn migrations_download_archive_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsDownloadArchiveForOrgPath>,
    ) -> types::MigrationsDownloadArchiveForOrgResponse {
        unimplemented!()
    }

    async fn migrations_unlock_repo_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsUnlockRepoForOrgPath>,
    ) -> types::MigrationsUnlockRepoForOrgResponse {
        unimplemented!()
    }

    async fn migrations_list_repos_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsListReposForOrgPath>,
        _query: types::MigrationsListReposForOrgQuery,
    ) -> types::MigrationsListReposForOrgResponse {
        unimplemented!()
    }

    async fn orgs_list_org_roles(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsListOrgRolesResponse {
        unimplemented!()
    }

    async fn orgs_revoke_all_org_roles_team(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRevokeAllOrgRolesTeamPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_revoke_org_role_team(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRevokeOrgRoleTeamPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_assign_team_to_org_role(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsAssignTeamToOrgRolePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_revoke_all_org_roles_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRevokeAllOrgRolesUserPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_revoke_org_role_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRevokeOrgRoleUserPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_assign_user_to_org_role(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsAssignUserToOrgRolePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_get_org_role(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetOrgRolePath>,
    ) -> types::OrgsGetOrgRoleResponse {
        unimplemented!()
    }

    async fn orgs_list_org_role_teams(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListOrgRoleTeamsPath>,
        _query: types::OrgsListOrgRoleTeamsQuery,
    ) -> types::OrgsListOrgRoleTeamsResponse {
        unimplemented!()
    }

    async fn orgs_list_org_role_users(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListOrgRoleUsersPath>,
        _query: types::OrgsListOrgRoleUsersQuery,
    ) -> types::OrgsListOrgRoleUsersResponse {
        unimplemented!()
    }

    async fn orgs_list_outside_collaborators(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListOutsideCollaboratorsQuery,
    ) -> types::OrgsListOutsideCollaboratorsResponse {
        unimplemented!()
    }

    async fn orgs_remove_outside_collaborator(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRemoveOutsideCollaboratorPath>,
    ) -> types::OrgsRemoveOutsideCollaboratorResponse {
        unimplemented!()
    }

    async fn orgs_convert_member_to_outside_collaborator(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsConvertMemberToOutsideCollaboratorPath>,
        _body: types::OrgsConvertMemberToOutsideCollaborator,
    ) -> types::OrgsConvertMemberToOutsideCollaboratorResponse {
        unimplemented!()
    }

    async fn packages_list_packages_for_organization(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::PackagesListPackagesForOrganizationQuery,
    ) -> types::PackagesListPackagesForOrganizationResponse {
        unimplemented!()
    }

    async fn packages_delete_package_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesDeletePackageForOrgPath>,
    ) -> types::PackagesDeletePackageForOrgResponse {
        unimplemented!()
    }

    async fn packages_get_package_for_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetPackageForOrganizationPath>,
    ) -> Result<types::Package, StatusCode> {
        unimplemented!()
    }

    async fn packages_restore_package_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesRestorePackageForOrgPath>,
        _query: types::PackagesRestorePackageForOrgQuery,
    ) -> types::PackagesRestorePackageForOrgResponse {
        unimplemented!()
    }

    async fn packages_get_all_package_versions_for_package_owned_by_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetAllPackageVersionsForPackageOwnedByOrgPath>,
        _query: types::PackagesGetAllPackageVersionsForPackageOwnedByOrgQuery,
    ) -> types::PackagesGetAllPackageVersionsForPackageOwnedByOrgResponse {
        unimplemented!()
    }

    async fn packages_delete_package_version_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesDeletePackageVersionForOrgPath>,
    ) -> types::PackagesDeletePackageVersionForOrgResponse {
        unimplemented!()
    }

    async fn packages_get_package_version_for_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetPackageVersionForOrganizationPath>,
    ) -> Result<types::PackageVersion, StatusCode> {
        unimplemented!()
    }

    async fn packages_restore_package_version_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesRestorePackageVersionForOrgPath>,
    ) -> types::PackagesRestorePackageVersionForOrgResponse {
        unimplemented!()
    }

    async fn orgs_list_pat_grant_requests(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListPatGrantRequestsQuery,
    ) -> types::OrgsListPatGrantRequestsResponse {
        unimplemented!()
    }

    async fn orgs_review_pat_grant_requests_in_bulk(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsReviewPatGrantRequestsInBulk,
    ) -> types::OrgsReviewPatGrantRequestsInBulkResponse {
        unimplemented!()
    }

    async fn orgs_review_pat_grant_request(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsReviewPatGrantRequestPath>,
        _body: types::OrgsReviewPatGrantRequest,
    ) -> types::OrgsReviewPatGrantRequestResponse {
        unimplemented!()
    }

    async fn orgs_list_pat_grant_request_repositories(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListPatGrantRequestRepositoriesPath>,
        _query: types::OrgsListPatGrantRequestRepositoriesQuery,
    ) -> types::OrgsListPatGrantRequestRepositoriesResponse {
        unimplemented!()
    }

    async fn orgs_list_pat_grants(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListPatGrantsQuery,
    ) -> types::OrgsListPatGrantsResponse {
        unimplemented!()
    }

    async fn orgs_update_pat_accesses(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsUpdatePatAccesses,
    ) -> types::OrgsUpdatePatAccessesResponse {
        unimplemented!()
    }

    async fn orgs_update_pat_access(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsUpdatePatAccessPath>,
        _body: types::OrgsUpdatePatAccess,
    ) -> types::OrgsUpdatePatAccessResponse {
        unimplemented!()
    }

    async fn orgs_list_pat_grant_repositories(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsListPatGrantRepositoriesPath>,
        _query: types::OrgsListPatGrantRepositoriesQuery,
    ) -> types::OrgsListPatGrantRepositoriesResponse {
        unimplemented!()
    }

    async fn private_registries_list_org_private_registries(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::PrivateRegistriesListOrgPrivateRegistriesQuery,
    ) -> types::PrivateRegistriesListOrgPrivateRegistriesResponse {
        unimplemented!()
    }

    async fn private_registries_create_org_private_registry(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::PrivateRegistriesCreateOrgPrivateRegistry,
    ) -> types::PrivateRegistriesCreateOrgPrivateRegistryResponse {
        unimplemented!()
    }

    async fn private_registries_get_org_public_key(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::PrivateRegistriesGetOrgPublicKeyResponse {
        unimplemented!()
    }

    async fn private_registries_delete_org_private_registry(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PrivateRegistriesDeleteOrgPrivateRegistryPath>,
    ) -> types::PrivateRegistriesDeleteOrgPrivateRegistryResponse {
        unimplemented!()
    }

    async fn private_registries_get_org_private_registry(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PrivateRegistriesGetOrgPrivateRegistryPath>,
    ) -> types::PrivateRegistriesGetOrgPrivateRegistryResponse {
        unimplemented!()
    }

    async fn private_registries_update_org_private_registry(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PrivateRegistriesUpdateOrgPrivateRegistryPath>,
        _body: types::PrivateRegistriesUpdateOrgPrivateRegistry,
    ) -> types::PrivateRegistriesUpdateOrgPrivateRegistryResponse {
        unimplemented!()
    }

    async fn projects_list_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ProjectsListForOrgQuery,
    ) -> types::ProjectsListForOrgResponse {
        unimplemented!()
    }

    async fn projects_get_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsGetForOrgPath>,
    ) -> types::ProjectsGetForOrgResponse {
        unimplemented!()
    }

    async fn projects_create_draft_item_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsCreateDraftItemForOrgPath>,
        _body: types::ProjectsCreateDraftItemForOrg,
    ) -> types::ProjectsCreateDraftItemForOrgResponse {
        unimplemented!()
    }

    async fn projects_list_fields_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsListFieldsForOrgPath>,
        _query: types::ProjectsListFieldsForOrgQuery,
    ) -> types::ProjectsListFieldsForOrgResponse {
        unimplemented!()
    }

    async fn projects_add_field_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsAddFieldForOrgPath>,
        _body: types::ProjectsAddFieldForOrg,
    ) -> types::ProjectsAddFieldForOrgResponse {
        unimplemented!()
    }

    async fn projects_get_field_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsGetFieldForOrgPath>,
    ) -> types::ProjectsGetFieldForOrgResponse {
        unimplemented!()
    }

    async fn projects_list_items_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsListItemsForOrgPath>,
        _query: types::ProjectsListItemsForOrgQuery,
    ) -> types::ProjectsListItemsForOrgResponse {
        unimplemented!()
    }

    async fn projects_add_item_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsAddItemForOrgPath>,
        _body: types::ProjectsAddItemForOrg,
    ) -> types::ProjectsAddItemForOrgResponse {
        unimplemented!()
    }

    async fn projects_delete_item_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsDeleteItemForOrgPath>,
    ) -> types::ProjectsDeleteItemForOrgResponse {
        unimplemented!()
    }

    async fn projects_get_org_item(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsGetOrgItemPath>,
        _query: types::ProjectsGetOrgItemQuery,
    ) -> types::ProjectsGetOrgItemResponse {
        unimplemented!()
    }

    async fn projects_update_item_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsUpdateItemForOrgPath>,
        _body: types::ProjectsUpdateItemForOrg,
    ) -> types::ProjectsUpdateItemForOrgResponse {
        unimplemented!()
    }

    async fn projects_create_view_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsCreateViewForOrgPath>,
        _body: types::ProjectsCreateViewForOrg,
    ) -> types::ProjectsCreateViewForOrgResponse {
        unimplemented!()
    }

    async fn projects_list_view_items_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsListViewItemsForOrgPath>,
        _query: types::ProjectsListViewItemsForOrgQuery,
    ) -> types::ProjectsListViewItemsForOrgResponse {
        unimplemented!()
    }

    async fn orgs_external_properties_for_repos_get_organization_app_installations(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsExternalPropertiesForReposGetOrganizationAppInstallationsResponse {
        unimplemented!()
    }

    async fn orgs_external_properties_for_repos_register_organization_app_installation(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsExternalPropertiesForReposRegisterOrganizationAppInstallation,
    ) -> types::OrgsExternalPropertiesForReposRegisterOrganizationAppInstallationResponse {
        unimplemented!()
    }

    async fn orgs_external_properties_for_repos_get_organization_definitions(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsExternalPropertiesForReposGetOrganizationDefinitionsResponse {
        unimplemented!()
    }

    async fn orgs_external_properties_for_repos_create_or_update_organization_values(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsExternalPropertiesForReposCreateOrUpdateOrganizationValues,
    ) -> types::OrgsExternalPropertiesForReposCreateOrUpdateOrganizationValuesResponse {
        unimplemented!()
    }

    async fn orgs_external_properties_for_repos_delete_organization_values(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsExternalPropertiesForReposDeleteOrganizationValuesPath,
        >,
    ) -> types::OrgsExternalPropertiesForReposDeleteOrganizationValuesResponse {
        unimplemented!()
    }

    async fn orgs_external_properties_for_repos_create_or_update_values_for_organization_property(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsExternalPropertiesForReposCreateOrUpdateValuesForOrganizationPropertyPath,
        >,
        _body: types::OrgsExternalPropertiesForReposCreateOrUpdateValuesForOrganizationProperty,
    ) -> types::OrgsExternalPropertiesForReposCreateOrUpdateValuesForOrganizationPropertyResponse
    {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_get_organization_definitions(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsCustomPropertiesForReposGetOrganizationDefinitionsResponse {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_create_or_update_organization_definitions(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationDefinitions,
    ) -> types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationDefinitionsResponse {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_delete_organization_definition(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsCustomPropertiesForReposDeleteOrganizationDefinitionPath,
        >,
    ) -> types::OrgsCustomPropertiesForReposDeleteOrganizationDefinitionResponse {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_get_organization_definition(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsCustomPropertiesForReposGetOrganizationDefinitionPath,
        >,
    ) -> types::OrgsCustomPropertiesForReposGetOrganizationDefinitionResponse {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_create_or_update_organization_definition(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationDefinitionPath,
        >,
        _body: types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationDefinition,
    ) -> types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationDefinitionResponse {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_get_organization_values(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsCustomPropertiesForReposGetOrganizationValuesQuery,
    ) -> types::OrgsCustomPropertiesForReposGetOrganizationValuesResponse {
        unimplemented!()
    }

    async fn orgs_custom_properties_for_repos_create_or_update_organization_values(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationValues,
    ) -> types::OrgsCustomPropertiesForReposCreateOrUpdateOrganizationValuesResponse {
        unimplemented!()
    }

    async fn orgs_list_public_members(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsListPublicMembersQuery,
    ) -> types::OrgsListPublicMembersResponse {
        unimplemented!()
    }

    async fn orgs_remove_public_membership_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRemovePublicMembershipForAuthenticatedUserPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_check_public_membership_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsCheckPublicMembershipForUserPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_set_public_membership_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsSetPublicMembershipForAuthenticatedUserPath>,
    ) -> types::OrgsSetPublicMembershipForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn repos_list_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ReposListForOrgQuery,
    ) -> types::ReposListForOrgResponse {
        unimplemented!()
    }

    async fn repos_create_in_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ReposCreateInOrg,
    ) -> types::ReposCreateInOrgResponse {
        unimplemented!()
    }

    async fn repos_get_org_rulesets(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ReposGetOrgRulesetsQuery,
    ) -> types::ReposGetOrgRulesetsResponse {
        unimplemented!()
    }

    async fn repos_create_org_ruleset(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::ReposCreateOrgRuleset,
    ) -> types::ReposCreateOrgRulesetResponse {
        unimplemented!()
    }

    async fn repos_get_org_rule_suites(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::ReposGetOrgRuleSuitesQuery,
    ) -> types::ReposGetOrgRuleSuitesResponse {
        unimplemented!()
    }

    async fn repos_get_org_rule_suite(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetOrgRuleSuitePath>,
        _query: types::ReposGetOrgRuleSuiteQuery,
    ) -> types::ReposGetOrgRuleSuiteResponse {
        unimplemented!()
    }

    async fn repos_delete_org_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteOrgRulesetPath>,
    ) -> types::ReposDeleteOrgRulesetResponse {
        unimplemented!()
    }

    async fn repos_get_org_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetOrgRulesetPath>,
    ) -> types::ReposGetOrgRulesetResponse {
        unimplemented!()
    }

    async fn repos_update_org_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateOrgRulesetPath>,
        _body: types::ReposUpdateOrgRuleset,
    ) -> types::ReposUpdateOrgRulesetResponse {
        unimplemented!()
    }

    async fn orgs_get_org_ruleset_history(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetOrgRulesetHistoryPath>,
        _query: types::OrgsGetOrgRulesetHistoryQuery,
    ) -> types::OrgsGetOrgRulesetHistoryResponse {
        unimplemented!()
    }

    async fn orgs_get_org_ruleset_version(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsGetOrgRulesetVersionPath>,
    ) -> types::OrgsGetOrgRulesetVersionResponse {
        unimplemented!()
    }

    async fn secret_scanning_list_alerts_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::SecretScanningListAlertsForOrgQuery,
    ) -> types::SecretScanningListAlertsForOrgResponse {
        unimplemented!()
    }

    async fn secret_scanning_bulk_delete_org_custom_patterns(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::SecretScanningBulkDeleteOrgCustomPatterns,
    ) -> types::SecretScanningBulkDeleteOrgCustomPatternsResponse {
        unimplemented!()
    }

    async fn secret_scanning_list_org_custom_patterns(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::SecretScanningListOrgCustomPatternsQuery,
    ) -> types::SecretScanningListOrgCustomPatternsResponse {
        unimplemented!()
    }

    async fn secret_scanning_bulk_create_org_custom_patterns(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::SecretScanningBulkCreateOrgCustomPatterns,
    ) -> types::SecretScanningBulkCreateOrgCustomPatternsResponse {
        unimplemented!()
    }

    async fn secret_scanning_update_org_custom_pattern(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningUpdateOrgCustomPatternPath>,
        _body: types::SecretScanningUpdateOrgCustomPattern,
    ) -> types::SecretScanningUpdateOrgCustomPatternResponse {
        unimplemented!()
    }

    async fn secret_scanning_list_org_pattern_configs(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::SecretScanningListOrgPatternConfigsResponse {
        unimplemented!()
    }

    async fn secret_scanning_update_org_pattern_configs(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::SecretScanningUpdateOrgPatternConfigs,
    ) -> types::SecretScanningUpdateOrgPatternConfigsResponse {
        unimplemented!()
    }

    async fn security_advisories_list_org_repository_advisories(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::SecurityAdvisoriesListOrgRepositoryAdvisoriesQuery,
    ) -> types::SecurityAdvisoriesListOrgRepositoryAdvisoriesResponse {
        unimplemented!()
    }

    async fn orgs_list_security_manager_teams(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::OrgsListSecurityManagerTeamsBody, StatusCode> {
        unimplemented!()
    }

    async fn orgs_remove_security_manager_team(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsRemoveSecurityManagerTeamPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_add_security_manager_team(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsAddSecurityManagerTeamPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_get_immutable_releases_settings(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> Result<types::ImmutableReleasesOrganizationSettings, StatusCode> {
        unimplemented!()
    }

    async fn orgs_set_immutable_releases_settings(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsSetImmutableReleasesSettings,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_get_immutable_releases_settings_repositories(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::OrgsGetImmutableReleasesSettingsRepositoriesQuery,
    ) -> Result<types::OrgsGetImmutableReleasesSettingsRepositoriesStatus200JsonBody, StatusCode>
    {
        unimplemented!()
    }

    async fn orgs_set_immutable_releases_settings_repositories(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsSetImmutableReleasesSettingsRepositories,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_disable_selected_repository_immutable_releases_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsDisableSelectedRepositoryImmutableReleasesOrganizationPath,
        >,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn orgs_enable_selected_repository_immutable_releases_organization(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::OrgsEnableSelectedRepositoryImmutableReleasesOrganizationPath,
        >,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn hosted_compute_list_network_configurations_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::HostedComputeListNetworkConfigurationsForOrgQuery,
    ) -> types::HostedComputeListNetworkConfigurationsForOrgResponse {
        unimplemented!()
    }

    async fn hosted_compute_create_network_configuration_for_org(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::HostedComputeCreateNetworkConfigurationForOrg,
    ) -> types::HostedComputeCreateNetworkConfigurationForOrgResponse {
        unimplemented!()
    }

    async fn hosted_compute_delete_network_configuration_from_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::HostedComputeDeleteNetworkConfigurationFromOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn hosted_compute_get_network_configuration_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::HostedComputeGetNetworkConfigurationForOrgPath>,
    ) -> types::HostedComputeGetNetworkConfigurationForOrgResponse {
        unimplemented!()
    }

    async fn hosted_compute_update_network_configuration_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::HostedComputeUpdateNetworkConfigurationForOrgPath>,
        _body: types::HostedComputeUpdateNetworkConfigurationForOrg,
    ) -> Result<types::NetworkConfiguration, StatusCode> {
        unimplemented!()
    }

    async fn hosted_compute_get_network_settings_for_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::HostedComputeGetNetworkSettingsForOrgPath>,
    ) -> types::HostedComputeGetNetworkSettingsForOrgResponse {
        unimplemented!()
    }

    async fn teams_list(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _query: types::TeamsListQuery,
    ) -> types::TeamsListResponse {
        unimplemented!()
    }

    async fn teams_create(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::TeamsCreate,
    ) -> types::TeamsCreateResponse {
        unimplemented!()
    }

    async fn teams_delete_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsDeleteInOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_get_by_name(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsGetByNamePath>,
    ) -> types::TeamsGetByNameResponse {
        unimplemented!()
    }

    async fn teams_update_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsUpdateInOrgPath>,
        _body: types::TeamsUpdateInOrg,
    ) -> types::TeamsUpdateInOrgResponse {
        unimplemented!()
    }

    async fn copilot_delete_copilot_team_customizations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotDeleteCopilotTeamCustomizationsPath>,
    ) -> types::CopilotDeleteCopilotTeamCustomizationsResponse {
        unimplemented!()
    }

    async fn copilot_get_copilot_team_customizations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotGetCopilotTeamCustomizationsPath>,
    ) -> types::CopilotGetCopilotTeamCustomizationsResponse {
        unimplemented!()
    }

    async fn copilot_set_copilot_team_customizations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSetCopilotTeamCustomizationsPath>,
        _body: types::CopilotSetCopilotTeamCustomizations,
    ) -> types::CopilotSetCopilotTeamCustomizationsResponse {
        unimplemented!()
    }

    async fn teams_list_pending_invitations_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsListPendingInvitationsInOrgPath>,
        _query: types::TeamsListPendingInvitationsInOrgQuery,
    ) -> types::TeamsListPendingInvitationsInOrgResponse {
        unimplemented!()
    }

    async fn teams_list_members_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsListMembersInOrgPath>,
        _query: types::TeamsListMembersInOrgQuery,
    ) -> types::TeamsListMembersInOrgResponse {
        unimplemented!()
    }

    async fn teams_remove_membership_for_user_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsRemoveMembershipForUserInOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_get_membership_for_user_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsGetMembershipForUserInOrgPath>,
    ) -> Result<types::TeamMembership, StatusCode> {
        unimplemented!()
    }

    async fn teams_add_or_update_membership_for_user_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsAddOrUpdateMembershipForUserInOrgPath>,
        _body: types::TeamsAddOrUpdateMembershipForUserInOrg,
    ) -> Result<types::TeamMembership, StatusCode> {
        unimplemented!()
    }

    async fn teams_list_repos_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsListReposInOrgPath>,
        _query: types::TeamsListReposInOrgQuery,
    ) -> types::TeamsListReposInOrgResponse {
        unimplemented!()
    }

    async fn teams_remove_repo_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsRemoveRepoInOrgPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_check_permissions_for_repo_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsCheckPermissionsForRepoInOrgPath>,
    ) -> types::TeamsCheckPermissionsForRepoInOrgResponse {
        unimplemented!()
    }

    async fn teams_add_or_update_repo_permissions_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsAddOrUpdateRepoPermissionsInOrgPath>,
        _body: types::TeamsAddOrUpdateRepoPermissionsInOrg,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_list_child_in_org(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsListChildInOrgPath>,
        _query: types::TeamsListChildInOrgQuery,
    ) -> types::TeamsListChildInOrgResponse {
        unimplemented!()
    }

    async fn orgs_enable_or_disable_security_product_on_all_org_repos(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::OrgsEnableOrDisableSecurityProductOnAllOrgReposPath>,
        _body: types::OrgsEnableOrDisableSecurityProductOnAllOrgRepos,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn rate_limit_get(_state: State<Self::State>) -> types::RateLimitGetResponse {
        unimplemented!()
    }

    async fn repos_delete(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeletePath>,
    ) -> types::ReposDeleteResponse {
        unimplemented!()
    }

    async fn repos_get(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPath>,
    ) -> types::ReposGetResponse {
        unimplemented!()
    }

    async fn repos_update(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdatePath>,
        _body: types::ReposUpdate,
    ) -> types::ReposUpdateResponse {
        unimplemented!()
    }

    async fn actions_list_artifacts_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListArtifactsForRepoPath>,
        _query: types::ActionsListArtifactsForRepoQuery,
    ) -> types::ActionsListArtifactsForRepoResponse {
        unimplemented!()
    }

    async fn actions_delete_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteArtifactPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetArtifactPath>,
    ) -> Result<types::Artifact, StatusCode> {
        unimplemented!()
    }

    async fn actions_download_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDownloadArtifactPath>,
    ) -> types::ActionsDownloadArtifactResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_retention_limit_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetActionsCacheRetentionLimitForRepositoryPath>,
    ) -> types::ActionsGetActionsCacheRetentionLimitForRepositoryResponse {
        unimplemented!()
    }

    async fn actions_set_actions_cache_retention_limit_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetActionsCacheRetentionLimitForRepositoryPath>,
        _body: types::ActionsSetActionsCacheRetentionLimitForRepository,
    ) -> types::ActionsSetActionsCacheRetentionLimitForRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_storage_limit_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetActionsCacheStorageLimitForRepositoryPath>,
    ) -> types::ActionsGetActionsCacheStorageLimitForRepositoryResponse {
        unimplemented!()
    }

    async fn actions_set_actions_cache_storage_limit_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetActionsCacheStorageLimitForRepositoryPath>,
        _body: types::ActionsSetActionsCacheStorageLimitForRepository,
    ) -> types::ActionsSetActionsCacheStorageLimitForRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_actions_cache_usage(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetActionsCacheUsagePath>,
    ) -> Result<types::ActionsCacheUsageByRepository, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_actions_cache_by_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteActionsCacheByKeyPath>,
        _query: types::ActionsDeleteActionsCacheByKeyQuery,
    ) -> Result<types::ActionsCacheList, StatusCode> {
        unimplemented!()
    }

    async fn actions_get_actions_cache_list(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetActionsCacheListPath>,
        _query: types::ActionsGetActionsCacheListQuery,
    ) -> types::ActionsGetActionsCacheListResponse {
        unimplemented!()
    }

    async fn actions_delete_actions_cache_by_id(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteActionsCacheByIdPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_concurrency_groups_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListConcurrencyGroupsForRepositoryPath>,
        _query: types::ActionsListConcurrencyGroupsForRepositoryQuery,
    ) -> types::ActionsListConcurrencyGroupsForRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_concurrency_group_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetConcurrencyGroupForRepositoryPath>,
        _query: types::ActionsGetConcurrencyGroupForRepositoryQuery,
    ) -> types::ActionsGetConcurrencyGroupForRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_job_for_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetJobForWorkflowRunPath>,
    ) -> Result<types::Job, StatusCode> {
        unimplemented!()
    }

    async fn actions_download_job_logs_for_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDownloadJobLogsForWorkflowRunPath>,
    ) -> types::ActionsDownloadJobLogsForWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_re_run_job_for_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsReRunJobForWorkflowRunPath>,
        _body: types::ActionsReRunJobForWorkflowRun,
    ) -> types::ActionsReRunJobForWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_download_step_logs_for_workflow_run_job(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDownloadStepLogsForWorkflowRunJobPath>,
    ) -> types::ActionsDownloadStepLogsForWorkflowRunJobResponse {
        unimplemented!()
    }

    async fn actions_get_custom_oidc_sub_claim_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetCustomOidcSubClaimForRepoPath>,
    ) -> types::ActionsGetCustomOidcSubClaimForRepoResponse {
        unimplemented!()
    }

    async fn actions_set_custom_oidc_sub_claim_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetCustomOidcSubClaimForRepoPath>,
        _body: types::ActionsSetCustomOidcSubClaimForRepo,
    ) -> types::ActionsSetCustomOidcSubClaimForRepoResponse {
        unimplemented!()
    }

    async fn actions_list_repo_organization_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRepoOrganizationSecretsPath>,
        _query: types::ActionsListRepoOrganizationSecretsQuery,
    ) -> types::ActionsListRepoOrganizationSecretsResponse {
        unimplemented!()
    }

    async fn actions_list_repo_organization_variables(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRepoOrganizationVariablesPath>,
        _query: types::ActionsListRepoOrganizationVariablesQuery,
    ) -> types::ActionsListRepoOrganizationVariablesResponse {
        unimplemented!()
    }

    async fn actions_get_github_actions_permissions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetGithubActionsPermissionsRepositoryPath>,
    ) -> Result<types::ActionsRepositoryPermissions, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_github_actions_permissions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetGithubActionsPermissionsRepositoryPath>,
        _body: types::ActionsSetGithubActionsPermissionsRepository,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_workflow_access_to_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetWorkflowAccessToRepositoryPath>,
    ) -> Result<types::ActionsWorkflowAccessToRepository, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_workflow_access_to_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetWorkflowAccessToRepositoryPath>,
        _body: types::ActionsSetWorkflowAccessToRepository,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_artifact_and_log_retention_settings_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetArtifactAndLogRetentionSettingsRepositoryPath>,
    ) -> types::ActionsGetArtifactAndLogRetentionSettingsRepositoryResponse {
        unimplemented!()
    }

    async fn actions_set_artifact_and_log_retention_settings_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetArtifactAndLogRetentionSettingsRepositoryPath>,
        _body: types::ActionsSetArtifactAndLogRetentionSettingsRepository,
    ) -> types::ActionsSetArtifactAndLogRetentionSettingsRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_fork_pr_contributor_approval_permissions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsGetForkPrContributorApprovalPermissionsRepositoryPath,
        >,
    ) -> types::ActionsGetForkPrContributorApprovalPermissionsRepositoryResponse {
        unimplemented!()
    }

    async fn actions_set_fork_pr_contributor_approval_permissions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsSetForkPrContributorApprovalPermissionsRepositoryPath,
        >,
        _body: types::ActionsSetForkPrContributorApprovalPermissionsRepository,
    ) -> types::ActionsSetForkPrContributorApprovalPermissionsRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_private_repo_fork_pr_workflows_settings_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsGetPrivateRepoForkPrWorkflowsSettingsRepositoryPath,
        >,
    ) -> types::ActionsGetPrivateRepoForkPrWorkflowsSettingsRepositoryResponse {
        unimplemented!()
    }

    async fn actions_set_private_repo_fork_pr_workflows_settings_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsSetPrivateRepoForkPrWorkflowsSettingsRepositoryPath,
        >,
        _body: types::ActionsSetPrivateRepoForkPrWorkflowsSettingsRepository,
    ) -> types::ActionsSetPrivateRepoForkPrWorkflowsSettingsRepositoryResponse {
        unimplemented!()
    }

    async fn actions_get_allowed_actions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetAllowedActionsRepositoryPath>,
    ) -> Result<types::SelectedActions, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_allowed_actions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetAllowedActionsRepositoryPath>,
        _body: types::ActionsSetAllowedActionsRepository,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_github_actions_default_workflow_permissions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsGetGithubActionsDefaultWorkflowPermissionsRepositoryPath,
        >,
    ) -> Result<types::ActionsGetDefaultWorkflowPermissions, StatusCode> {
        unimplemented!()
    }

    async fn actions_set_github_actions_default_workflow_permissions_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsSetGithubActionsDefaultWorkflowPermissionsRepositoryPath,
        >,
        _body: types::ActionsSetGithubActionsDefaultWorkflowPermissionsRepository,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_repo_actions_policies(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRepoActionsPoliciesPath>,
        _query: types::ActionsGetRepoActionsPoliciesQuery,
    ) -> types::ActionsGetRepoActionsPoliciesResponse {
        unimplemented!()
    }

    async fn actions_create_repo_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateRepoActionsPolicyPath>,
        _body: types::ActionsCreateRepoActionsPolicy,
    ) -> types::ActionsCreateRepoActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_delete_repo_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteRepoActionsPolicyPath>,
    ) -> types::ActionsDeleteRepoActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_get_repo_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRepoActionsPolicyPath>,
    ) -> types::ActionsGetRepoActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_update_repo_actions_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateRepoActionsPolicyPath>,
        _body: types::ActionsUpdateRepoActionsPolicy,
    ) -> types::ActionsUpdateRepoActionsPolicyResponse {
        unimplemented!()
    }

    async fn actions_list_self_hosted_runners_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListSelfHostedRunnersForRepoPath>,
        _query: types::ActionsListSelfHostedRunnersForRepoQuery,
    ) -> types::ActionsListSelfHostedRunnersForRepoResponse {
        unimplemented!()
    }

    async fn actions_get_runner_version_deprecation_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRunnerVersionDeprecationForRepoPath>,
    ) -> Result<types::ActionsGetRunnerVersionDeprecationForRepoStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_runner_applications_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRunnerApplicationsForRepoPath>,
    ) -> Result<types::ActionsListRunnerApplicationsForRepoBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_generate_runner_jitconfig_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGenerateRunnerJitconfigForRepoPath>,
        _body: types::ActionsGenerateRunnerJitconfigForRepo,
    ) -> types::ActionsGenerateRunnerJitconfigForRepoResponse {
        unimplemented!()
    }

    async fn actions_create_registration_token_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateRegistrationTokenForRepoPath>,
    ) -> types::ActionsCreateRegistrationTokenForRepoResponse {
        unimplemented!()
    }

    async fn actions_create_remove_token_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateRemoveTokenForRepoPath>,
    ) -> types::ActionsCreateRemoveTokenForRepoResponse {
        unimplemented!()
    }

    async fn actions_delete_self_hosted_runner_from_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteSelfHostedRunnerFromRepoPath>,
    ) -> types::ActionsDeleteSelfHostedRunnerFromRepoResponse {
        unimplemented!()
    }

    async fn actions_get_self_hosted_runner_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetSelfHostedRunnerForRepoPath>,
    ) -> Result<types::Runner, StatusCode> {
        unimplemented!()
    }

    async fn actions_remove_all_custom_labels_from_self_hosted_runner_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ActionsRemoveAllCustomLabelsFromSelfHostedRunnerForRepoPath,
        >,
    ) -> types::ActionsRemoveAllCustomLabelsFromSelfHostedRunnerForRepoResponse {
        unimplemented!()
    }

    async fn actions_list_labels_for_self_hosted_runner_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListLabelsForSelfHostedRunnerForRepoPath>,
    ) -> types::ActionsListLabelsForSelfHostedRunnerForRepoResponse {
        unimplemented!()
    }

    async fn actions_add_custom_labels_to_self_hosted_runner_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsAddCustomLabelsToSelfHostedRunnerForRepoPath>,
        _body: types::ActionsAddCustomLabelsToSelfHostedRunnerForRepo,
    ) -> types::ActionsAddCustomLabelsToSelfHostedRunnerForRepoResponse {
        unimplemented!()
    }

    async fn actions_set_custom_labels_for_self_hosted_runner_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsSetCustomLabelsForSelfHostedRunnerForRepoPath>,
        _body: types::ActionsSetCustomLabelsForSelfHostedRunnerForRepo,
    ) -> types::ActionsSetCustomLabelsForSelfHostedRunnerForRepoResponse {
        unimplemented!()
    }

    async fn actions_remove_custom_label_from_self_hosted_runner_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsRemoveCustomLabelFromSelfHostedRunnerForRepoPath>,
    ) -> types::ActionsRemoveCustomLabelFromSelfHostedRunnerForRepoResponse {
        unimplemented!()
    }

    async fn actions_list_workflow_runs_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListWorkflowRunsForRepoPath>,
        _query: types::ActionsListWorkflowRunsForRepoQuery,
    ) -> types::ActionsListWorkflowRunsForRepoResponse {
        unimplemented!()
    }

    async fn actions_delete_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteWorkflowRunPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetWorkflowRunPath>,
        _query: types::ActionsGetWorkflowRunQuery,
    ) -> Result<types::WorkflowRun, StatusCode> {
        unimplemented!()
    }

    async fn actions_get_reviews_for_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetReviewsForRunPath>,
    ) -> Result<types::ActionsGetReviewsForRunBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_approve_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsApproveWorkflowRunPath>,
    ) -> types::ActionsApproveWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_list_workflow_run_artifacts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListWorkflowRunArtifactsPath>,
        _query: types::ActionsListWorkflowRunArtifactsQuery,
    ) -> types::ActionsListWorkflowRunArtifactsResponse {
        unimplemented!()
    }

    async fn actions_get_workflow_run_attempt(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetWorkflowRunAttemptPath>,
        _query: types::ActionsGetWorkflowRunAttemptQuery,
    ) -> Result<types::WorkflowRun, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_jobs_for_workflow_run_attempt(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListJobsForWorkflowRunAttemptPath>,
        _query: types::ActionsListJobsForWorkflowRunAttemptQuery,
    ) -> types::ActionsListJobsForWorkflowRunAttemptResponse {
        unimplemented!()
    }

    async fn actions_download_workflow_run_attempt_logs(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDownloadWorkflowRunAttemptLogsPath>,
    ) -> types::ActionsDownloadWorkflowRunAttemptLogsResponse {
        unimplemented!()
    }

    async fn actions_cancel_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCancelWorkflowRunPath>,
    ) -> types::ActionsCancelWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_list_concurrency_groups_for_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListConcurrencyGroupsForWorkflowRunPath>,
        _query: types::ActionsListConcurrencyGroupsForWorkflowRunQuery,
    ) -> types::ActionsListConcurrencyGroupsForWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_review_custom_gates_for_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsReviewCustomGatesForRunPath>,
        _body: types::ActionsReviewCustomGatesForRun,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_force_cancel_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsForceCancelWorkflowRunPath>,
    ) -> types::ActionsForceCancelWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_list_jobs_for_workflow_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListJobsForWorkflowRunPath>,
        _query: types::ActionsListJobsForWorkflowRunQuery,
    ) -> types::ActionsListJobsForWorkflowRunResponse {
        unimplemented!()
    }

    async fn actions_delete_workflow_run_logs(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteWorkflowRunLogsPath>,
    ) -> types::ActionsDeleteWorkflowRunLogsResponse {
        unimplemented!()
    }

    async fn actions_download_workflow_run_logs(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDownloadWorkflowRunLogsPath>,
    ) -> types::ActionsDownloadWorkflowRunLogsResponse {
        unimplemented!()
    }

    async fn actions_get_pending_deployments_for_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetPendingDeploymentsForRunPath>,
    ) -> Result<types::ActionsGetPendingDeploymentsForRunBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_review_pending_deployments_for_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsReviewPendingDeploymentsForRunPath>,
        _body: types::ActionsReviewPendingDeploymentsForRun,
    ) -> Result<types::ActionsReviewPendingDeploymentsForRunResponseBody, StatusCode> {
        unimplemented!()
    }

    async fn actions_re_run_workflow(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsReRunWorkflowPath>,
        _body: types::ActionsReRunWorkflow,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_re_run_workflow_failed_jobs(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsReRunWorkflowFailedJobsPath>,
        _body: types::ActionsReRunWorkflowFailedJobs,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_workflow_run_usage(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetWorkflowRunUsagePath>,
    ) -> Result<types::WorkflowRunUsage, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_repo_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRepoSecretsPath>,
        _query: types::ActionsListRepoSecretsQuery,
    ) -> types::ActionsListRepoSecretsResponse {
        unimplemented!()
    }

    async fn actions_get_repo_public_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRepoPublicKeyPath>,
    ) -> Result<types::ActionsPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteRepoSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRepoSecretPath>,
    ) -> Result<types::ActionsSecret, StatusCode> {
        unimplemented!()
    }

    async fn actions_create_or_update_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateOrUpdateRepoSecretPath>,
        _body: types::ActionsCreateOrUpdateRepoSecret,
    ) -> types::ActionsCreateOrUpdateRepoSecretResponse {
        unimplemented!()
    }

    async fn actions_list_repo_variables(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRepoVariablesPath>,
        _query: types::ActionsListRepoVariablesQuery,
    ) -> types::ActionsListRepoVariablesResponse {
        unimplemented!()
    }

    async fn actions_create_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateRepoVariablePath>,
        _body: types::ActionsCreateRepoVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteRepoVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetRepoVariablePath>,
    ) -> Result<types::ActionsVariable, StatusCode> {
        unimplemented!()
    }

    async fn actions_update_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateRepoVariablePath>,
        _body: types::ActionsUpdateRepoVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_repo_workflows(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListRepoWorkflowsPath>,
        _query: types::ActionsListRepoWorkflowsQuery,
    ) -> types::ActionsListRepoWorkflowsResponse {
        unimplemented!()
    }

    async fn actions_get_workflow(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetWorkflowPath>,
    ) -> Result<types::Workflow, StatusCode> {
        unimplemented!()
    }

    async fn actions_disable_workflow(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDisableWorkflowPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_create_workflow_dispatch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateWorkflowDispatchPath>,
        _body: types::ActionsCreateWorkflowDispatch,
    ) -> types::ActionsCreateWorkflowDispatchResponse {
        unimplemented!()
    }

    async fn actions_enable_workflow(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsEnableWorkflowPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_list_workflow_runs(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListWorkflowRunsPath>,
        _query: types::ActionsListWorkflowRunsQuery,
    ) -> types::ActionsListWorkflowRunsResponse {
        unimplemented!()
    }

    async fn actions_get_workflow_usage(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetWorkflowUsagePath>,
    ) -> Result<types::WorkflowUsage, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_activities(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListActivitiesPath>,
        _query: types::ReposListActivitiesQuery,
    ) -> types::ReposListActivitiesResponse {
        unimplemented!()
    }

    async fn agents_list_repo_organization_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsListRepoOrganizationSecretsPath>,
        _query: types::AgentsListRepoOrganizationSecretsQuery,
    ) -> types::AgentsListRepoOrganizationSecretsResponse {
        unimplemented!()
    }

    async fn agents_list_repo_organization_variables(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsListRepoOrganizationVariablesPath>,
        _query: types::AgentsListRepoOrganizationVariablesQuery,
    ) -> types::AgentsListRepoOrganizationVariablesResponse {
        unimplemented!()
    }

    async fn agents_list_repo_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsListRepoSecretsPath>,
        _query: types::AgentsListRepoSecretsQuery,
    ) -> types::AgentsListRepoSecretsResponse {
        unimplemented!()
    }

    async fn agents_get_repo_public_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsGetRepoPublicKeyPath>,
    ) -> Result<types::ActionsPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn agents_delete_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsDeleteRepoSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_get_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsGetRepoSecretPath>,
    ) -> Result<types::ActionsSecret, StatusCode> {
        unimplemented!()
    }

    async fn agents_create_or_update_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsCreateOrUpdateRepoSecretPath>,
        _body: types::AgentsCreateOrUpdateRepoSecret,
    ) -> types::AgentsCreateOrUpdateRepoSecretResponse {
        unimplemented!()
    }

    async fn agents_list_repo_variables(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsListRepoVariablesPath>,
        _query: types::AgentsListRepoVariablesQuery,
    ) -> types::AgentsListRepoVariablesResponse {
        unimplemented!()
    }

    async fn agents_create_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsCreateRepoVariablePath>,
        _body: types::AgentsCreateRepoVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_delete_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsDeleteRepoVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn agents_get_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsGetRepoVariablePath>,
    ) -> Result<types::ActionsVariable, StatusCode> {
        unimplemented!()
    }

    async fn agents_update_repo_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AgentsUpdateRepoVariablePath>,
        _body: types::AgentsUpdateRepoVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn issues_list_assignees(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListAssigneesPath>,
        _query: types::IssuesListAssigneesQuery,
    ) -> types::IssuesListAssigneesResponse {
        unimplemented!()
    }

    async fn issues_check_user_can_be_assigned(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCheckUserCanBeAssignedPath>,
    ) -> types::IssuesCheckUserCanBeAssignedResponse {
        unimplemented!()
    }

    async fn repos_create_attestation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateAttestationPath>,
        _body: types::ReposCreateAttestation,
    ) -> types::ReposCreateAttestationResponse {
        unimplemented!()
    }

    async fn repos_list_attestations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListAttestationsPath>,
        _query: types::ReposListAttestationsQuery,
    ) -> Result<types::ReposListAttestationsStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_autolinks(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListAutolinksPath>,
    ) -> Result<types::ReposListAutolinksBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_create_autolink(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateAutolinkPath>,
        _body: types::ReposCreateAutolink,
    ) -> types::ReposCreateAutolinkResponse {
        unimplemented!()
    }

    async fn repos_delete_autolink(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteAutolinkPath>,
    ) -> types::ReposDeleteAutolinkResponse {
        unimplemented!()
    }

    async fn repos_get_autolink(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAutolinkPath>,
    ) -> types::ReposGetAutolinkResponse {
        unimplemented!()
    }

    async fn repos_disable_automated_security_fixes(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDisableAutomatedSecurityFixesPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_check_automated_security_fixes(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCheckAutomatedSecurityFixesPath>,
    ) -> Result<types::CheckAutomatedSecurityFixes, StatusCode> {
        unimplemented!()
    }

    async fn repos_enable_automated_security_fixes(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposEnableAutomatedSecurityFixesPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_list_branches(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListBranchesPath>,
        _query: types::ReposListBranchesQuery,
    ) -> types::ReposListBranchesResponse {
        unimplemented!()
    }

    async fn repos_get_branch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetBranchPath>,
    ) -> types::ReposGetBranchResponse {
        unimplemented!()
    }

    async fn repos_delete_branch_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteBranchProtectionPath>,
    ) -> types::ReposDeleteBranchProtectionResponse {
        unimplemented!()
    }

    async fn repos_get_branch_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetBranchProtectionPath>,
    ) -> types::ReposGetBranchProtectionResponse {
        unimplemented!()
    }

    async fn repos_update_branch_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateBranchProtectionPath>,
        _body: types::ReposUpdateBranchProtection,
    ) -> types::ReposUpdateBranchProtectionResponse {
        unimplemented!()
    }

    async fn repos_delete_admin_branch_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteAdminBranchProtectionPath>,
    ) -> types::ReposDeleteAdminBranchProtectionResponse {
        unimplemented!()
    }

    async fn repos_get_admin_branch_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAdminBranchProtectionPath>,
    ) -> Result<types::ProtectedBranchAdminEnforced, StatusCode> {
        unimplemented!()
    }

    async fn repos_set_admin_branch_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposSetAdminBranchProtectionPath>,
    ) -> Result<types::ProtectedBranchAdminEnforced, StatusCode> {
        unimplemented!()
    }

    async fn repos_delete_pull_request_review_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeletePullRequestReviewProtectionPath>,
    ) -> types::ReposDeletePullRequestReviewProtectionResponse {
        unimplemented!()
    }

    async fn repos_get_pull_request_review_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPullRequestReviewProtectionPath>,
    ) -> Result<types::ProtectedBranchPullRequestReview, StatusCode> {
        unimplemented!()
    }

    async fn repos_update_pull_request_review_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdatePullRequestReviewProtectionPath>,
        _body: types::ReposUpdatePullRequestReviewProtection,
    ) -> types::ReposUpdatePullRequestReviewProtectionResponse {
        unimplemented!()
    }

    async fn repos_delete_commit_signature_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteCommitSignatureProtectionPath>,
    ) -> types::ReposDeleteCommitSignatureProtectionResponse {
        unimplemented!()
    }

    async fn repos_get_commit_signature_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCommitSignatureProtectionPath>,
    ) -> types::ReposGetCommitSignatureProtectionResponse {
        unimplemented!()
    }

    async fn repos_create_commit_signature_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateCommitSignatureProtectionPath>,
    ) -> types::ReposCreateCommitSignatureProtectionResponse {
        unimplemented!()
    }

    async fn repos_remove_status_check_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRemoveStatusCheckProtectionPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_status_checks_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetStatusChecksProtectionPath>,
    ) -> types::ReposGetStatusChecksProtectionResponse {
        unimplemented!()
    }

    async fn repos_update_status_check_protection(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateStatusCheckProtectionPath>,
        _body: types::ReposUpdateStatusCheckProtection,
    ) -> types::ReposUpdateStatusCheckProtectionResponse {
        unimplemented!()
    }

    async fn repos_remove_status_check_contexts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRemoveStatusCheckContextsPath>,
        _body: types::ReposRemoveStatusCheckContexts,
    ) -> types::ReposRemoveStatusCheckContextsResponse {
        unimplemented!()
    }

    async fn repos_get_all_status_check_contexts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAllStatusCheckContextsPath>,
    ) -> types::ReposGetAllStatusCheckContextsResponse {
        unimplemented!()
    }

    async fn repos_add_status_check_contexts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposAddStatusCheckContextsPath>,
        _body: types::ReposAddStatusCheckContexts,
    ) -> types::ReposAddStatusCheckContextsResponse {
        unimplemented!()
    }

    async fn repos_set_status_check_contexts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposSetStatusCheckContextsPath>,
        _body: types::ReposSetStatusCheckContexts,
    ) -> types::ReposSetStatusCheckContextsResponse {
        unimplemented!()
    }

    async fn repos_delete_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteAccessRestrictionsPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAccessRestrictionsPath>,
    ) -> types::ReposGetAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_remove_app_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRemoveAppAccessRestrictionsPath>,
        _body: types::ReposRemoveAppAccessRestrictions,
    ) -> types::ReposRemoveAppAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_get_apps_with_access_to_protected_branch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAppsWithAccessToProtectedBranchPath>,
    ) -> types::ReposGetAppsWithAccessToProtectedBranchResponse {
        unimplemented!()
    }

    async fn repos_add_app_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposAddAppAccessRestrictionsPath>,
        _body: types::ReposAddAppAccessRestrictions,
    ) -> types::ReposAddAppAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_set_app_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposSetAppAccessRestrictionsPath>,
        _body: types::ReposSetAppAccessRestrictions,
    ) -> types::ReposSetAppAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_remove_team_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRemoveTeamAccessRestrictionsPath>,
        _body: types::ReposRemoveTeamAccessRestrictions,
    ) -> types::ReposRemoveTeamAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_get_teams_with_access_to_protected_branch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetTeamsWithAccessToProtectedBranchPath>,
    ) -> types::ReposGetTeamsWithAccessToProtectedBranchResponse {
        unimplemented!()
    }

    async fn repos_add_team_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposAddTeamAccessRestrictionsPath>,
        _body: types::ReposAddTeamAccessRestrictions,
    ) -> types::ReposAddTeamAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_set_team_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposSetTeamAccessRestrictionsPath>,
        _body: types::ReposSetTeamAccessRestrictions,
    ) -> types::ReposSetTeamAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_remove_user_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRemoveUserAccessRestrictionsPath>,
        _body: types::ReposRemoveUserAccessRestrictions,
    ) -> types::ReposRemoveUserAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_get_users_with_access_to_protected_branch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetUsersWithAccessToProtectedBranchPath>,
    ) -> types::ReposGetUsersWithAccessToProtectedBranchResponse {
        unimplemented!()
    }

    async fn repos_add_user_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposAddUserAccessRestrictionsPath>,
        _body: types::ReposAddUserAccessRestrictions,
    ) -> types::ReposAddUserAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_set_user_access_restrictions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposSetUserAccessRestrictionsPath>,
        _body: types::ReposSetUserAccessRestrictions,
    ) -> types::ReposSetUserAccessRestrictionsResponse {
        unimplemented!()
    }

    async fn repos_rename_branch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRenameBranchPath>,
        _body: types::ReposRenameBranch,
    ) -> types::ReposRenameBranchResponse {
        unimplemented!()
    }

    async fn checks_create(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksCreatePath>,
        _body: types::ChecksCreate,
    ) -> types::ChecksCreateResponse {
        unimplemented!()
    }

    async fn checks_get(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksGetPath>,
    ) -> Result<types::CheckRun, StatusCode> {
        unimplemented!()
    }

    async fn checks_update(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksUpdatePath>,
        _body: types::ChecksUpdate,
    ) -> Result<types::CheckRun, StatusCode> {
        unimplemented!()
    }

    async fn checks_list_annotations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksListAnnotationsPath>,
        _query: types::ChecksListAnnotationsQuery,
    ) -> types::ChecksListAnnotationsResponse {
        unimplemented!()
    }

    async fn checks_rerequest_run(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksRerequestRunPath>,
    ) -> types::ChecksRerequestRunResponse {
        unimplemented!()
    }

    async fn checks_create_suite(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksCreateSuitePath>,
        _body: types::ChecksCreateSuite,
    ) -> types::ChecksCreateSuiteResponse {
        unimplemented!()
    }

    async fn checks_set_suites_preferences(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksSetSuitesPreferencesPath>,
        _body: types::ChecksSetSuitesPreferences,
    ) -> Result<types::CheckSuitePreference, StatusCode> {
        unimplemented!()
    }

    async fn checks_get_suite(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksGetSuitePath>,
    ) -> Result<types::CheckSuite, StatusCode> {
        unimplemented!()
    }

    async fn checks_list_for_suite(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksListForSuitePath>,
        _query: types::ChecksListForSuiteQuery,
    ) -> types::ChecksListForSuiteResponse {
        unimplemented!()
    }

    async fn checks_rerequest_suite(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksRerequestSuitePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn code_quality_list_findings_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeQualityListFindingsForRepoPath>,
        _query: types::CodeQualityListFindingsForRepoQuery,
    ) -> types::CodeQualityListFindingsForRepoResponse {
        unimplemented!()
    }

    async fn code_quality_get_finding(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeQualityGetFindingPath>,
    ) -> types::CodeQualityGetFindingResponse {
        unimplemented!()
    }

    async fn code_quality_get_setup(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeQualityGetSetupPath>,
    ) -> types::CodeQualityGetSetupResponse {
        unimplemented!()
    }

    async fn code_quality_update_setup(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeQualityUpdateSetupPath>,
        _body: types::CodeQualityUpdateSetup,
    ) -> types::CodeQualityUpdateSetupResponse {
        unimplemented!()
    }

    async fn code_scanning_get_ai_scan_enablement(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetAiScanEnablementPath>,
    ) -> types::CodeScanningGetAiScanEnablementResponse {
        unimplemented!()
    }

    async fn code_scanning_update_ai_scan_enablement(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningUpdateAiScanEnablementPath>,
        _body: types::CodeScanningUpdateAiScanEnablement,
    ) -> types::CodeScanningUpdateAiScanEnablementResponse {
        unimplemented!()
    }

    async fn code_scanning_list_alerts_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningListAlertsForRepoPath>,
        _query: types::CodeScanningListAlertsForRepoQuery,
    ) -> types::CodeScanningListAlertsForRepoResponse {
        unimplemented!()
    }

    async fn code_scanning_get_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetAlertPath>,
    ) -> types::CodeScanningGetAlertResponse {
        unimplemented!()
    }

    async fn code_scanning_update_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningUpdateAlertPath>,
        _body: types::CodeScanningUpdateAlert,
    ) -> types::CodeScanningUpdateAlertResponse {
        unimplemented!()
    }

    async fn code_scanning_get_autofix(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetAutofixPath>,
    ) -> types::CodeScanningGetAutofixResponse {
        unimplemented!()
    }

    async fn code_scanning_create_autofix(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningCreateAutofixPath>,
    ) -> types::CodeScanningCreateAutofixResponse {
        unimplemented!()
    }

    async fn code_scanning_commit_autofix(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningCommitAutofixPath>,
        _body: types::CodeScanningCommitAutofix,
    ) -> types::CodeScanningCommitAutofixResponse {
        unimplemented!()
    }

    async fn code_scanning_list_alert_instances(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningListAlertInstancesPath>,
        _query: types::CodeScanningListAlertInstancesQuery,
    ) -> types::CodeScanningListAlertInstancesResponse {
        unimplemented!()
    }

    async fn code_scanning_list_recent_analyses(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningListRecentAnalysesPath>,
        _query: types::CodeScanningListRecentAnalysesQuery,
    ) -> types::CodeScanningListRecentAnalysesResponse {
        unimplemented!()
    }

    async fn code_scanning_delete_analysis(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningDeleteAnalysisPath>,
        _query: types::CodeScanningDeleteAnalysisQuery,
    ) -> types::CodeScanningDeleteAnalysisResponse {
        unimplemented!()
    }

    async fn code_scanning_get_analysis(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetAnalysisPath>,
        _accept: types::Accept,
    ) -> types::CodeScanningGetAnalysisResponse {
        unimplemented!()
    }

    async fn code_scanning_list_codeql_databases(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningListCodeqlDatabasesPath>,
    ) -> types::CodeScanningListCodeqlDatabasesResponse {
        unimplemented!()
    }

    async fn code_scanning_delete_codeql_database(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningDeleteCodeqlDatabasePath>,
    ) -> types::CodeScanningDeleteCodeqlDatabaseResponse {
        unimplemented!()
    }

    async fn code_scanning_get_codeql_database(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetCodeqlDatabasePath>,
    ) -> types::CodeScanningGetCodeqlDatabaseResponse {
        unimplemented!()
    }

    async fn code_scanning_create_variant_analysis(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningCreateVariantAnalysisPath>,
        _body: types::CodeScanningCreateVariantAnalysis,
    ) -> types::CodeScanningCreateVariantAnalysisResponse {
        unimplemented!()
    }

    async fn code_scanning_get_variant_analysis(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetVariantAnalysisPath>,
    ) -> types::CodeScanningGetVariantAnalysisResponse {
        unimplemented!()
    }

    async fn code_scanning_get_variant_analysis_repo_task(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetVariantAnalysisRepoTaskPath>,
    ) -> types::CodeScanningGetVariantAnalysisRepoTaskResponse {
        unimplemented!()
    }

    async fn code_scanning_get_default_setup(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetDefaultSetupPath>,
    ) -> types::CodeScanningGetDefaultSetupResponse {
        unimplemented!()
    }

    async fn code_scanning_update_default_setup(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningUpdateDefaultSetupPath>,
        _body: types::CodeScanningUpdateDefaultSetup,
    ) -> types::CodeScanningUpdateDefaultSetupResponse {
        unimplemented!()
    }

    async fn code_scanning_upload_sarif(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningUploadSarifPath>,
        _body: types::CodeScanningUploadSarif,
    ) -> types::CodeScanningUploadSarifResponse {
        unimplemented!()
    }

    async fn code_scanning_get_sarif(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeScanningGetSarifPath>,
    ) -> types::CodeScanningGetSarifResponse {
        unimplemented!()
    }

    async fn code_security_get_configuration_for_repository(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodeSecurityGetConfigurationForRepositoryPath>,
    ) -> types::CodeSecurityGetConfigurationForRepositoryResponse {
        unimplemented!()
    }

    async fn repos_codeowners_errors(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCodeownersErrorsPath>,
        _query: types::ReposCodeownersErrorsQuery,
    ) -> Result<types::CodeownersErrors, StatusCode> {
        unimplemented!()
    }

    async fn codespaces_list_in_repository_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesListInRepositoryForAuthenticatedUserPath>,
        _query: types::CodespacesListInRepositoryForAuthenticatedUserQuery,
    ) -> types::CodespacesListInRepositoryForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_create_with_repo_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesCreateWithRepoForAuthenticatedUserPath>,
        _body: types::CodespacesCreateWithRepoForAuthenticatedUser,
    ) -> types::CodespacesCreateWithRepoForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_list_devcontainers_in_repository_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::CodespacesListDevcontainersInRepositoryForAuthenticatedUserPath,
        >,
        _query: types::CodespacesListDevcontainersInRepositoryForAuthenticatedUserQuery,
    ) -> types::CodespacesListDevcontainersInRepositoryForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_repo_machines_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesRepoMachinesForAuthenticatedUserPath>,
        _query: types::CodespacesRepoMachinesForAuthenticatedUserQuery,
    ) -> types::CodespacesRepoMachinesForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_pre_flight_with_repo_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesPreFlightWithRepoForAuthenticatedUserPath>,
        _query: types::CodespacesPreFlightWithRepoForAuthenticatedUserQuery,
    ) -> types::CodespacesPreFlightWithRepoForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_check_permissions_for_devcontainer(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesCheckPermissionsForDevcontainerPath>,
        _query: types::CodespacesCheckPermissionsForDevcontainerQuery,
    ) -> types::CodespacesCheckPermissionsForDevcontainerResponse {
        unimplemented!()
    }

    async fn codespaces_list_repo_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesListRepoSecretsPath>,
        _query: types::CodespacesListRepoSecretsQuery,
    ) -> types::CodespacesListRepoSecretsResponse {
        unimplemented!()
    }

    async fn codespaces_get_repo_public_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesGetRepoPublicKeyPath>,
    ) -> Result<types::CodespacesPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn codespaces_delete_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesDeleteRepoSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn codespaces_get_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesGetRepoSecretPath>,
    ) -> Result<types::RepoCodespacesSecret, StatusCode> {
        unimplemented!()
    }

    async fn codespaces_create_or_update_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesCreateOrUpdateRepoSecretPath>,
        _body: types::CodespacesCreateOrUpdateRepoSecret,
    ) -> types::CodespacesCreateOrUpdateRepoSecretResponse {
        unimplemented!()
    }

    async fn repos_list_collaborators(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListCollaboratorsPath>,
        _query: types::ReposListCollaboratorsQuery,
    ) -> types::ReposListCollaboratorsResponse {
        unimplemented!()
    }

    async fn repos_remove_collaborator(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRemoveCollaboratorPath>,
    ) -> types::ReposRemoveCollaboratorResponse {
        unimplemented!()
    }

    async fn repos_check_collaborator(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCheckCollaboratorPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_add_collaborator(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposAddCollaboratorPath>,
        _body: types::ReposAddCollaborator,
    ) -> types::ReposAddCollaboratorResponse {
        unimplemented!()
    }

    async fn repos_get_collaborator_permission_level(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCollaboratorPermissionLevelPath>,
    ) -> types::ReposGetCollaboratorPermissionLevelResponse {
        unimplemented!()
    }

    async fn repos_list_commit_comments_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListCommitCommentsForRepoPath>,
        _query: types::ReposListCommitCommentsForRepoQuery,
    ) -> types::ReposListCommitCommentsForRepoResponse {
        unimplemented!()
    }

    async fn repos_delete_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteCommitCommentPath>,
    ) -> types::ReposDeleteCommitCommentResponse {
        unimplemented!()
    }

    async fn repos_get_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCommitCommentPath>,
    ) -> types::ReposGetCommitCommentResponse {
        unimplemented!()
    }

    async fn repos_update_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateCommitCommentPath>,
        _body: types::ReposUpdateCommitComment,
    ) -> types::ReposUpdateCommitCommentResponse {
        unimplemented!()
    }

    async fn reactions_list_for_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsListForCommitCommentPath>,
        _query: types::ReactionsListForCommitCommentQuery,
    ) -> types::ReactionsListForCommitCommentResponse {
        unimplemented!()
    }

    async fn reactions_create_for_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsCreateForCommitCommentPath>,
        _body: types::ReactionsCreateForCommitComment,
    ) -> types::ReactionsCreateForCommitCommentResponse {
        unimplemented!()
    }

    async fn reactions_delete_for_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsDeleteForCommitCommentPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_list_commits(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListCommitsPath>,
        _query: types::ReposListCommitsQuery,
    ) -> types::ReposListCommitsResponse {
        unimplemented!()
    }

    async fn repos_list_branches_for_head_commit(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListBranchesForHeadCommitPath>,
    ) -> types::ReposListBranchesForHeadCommitResponse {
        unimplemented!()
    }

    async fn repos_list_comments_for_commit(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListCommentsForCommitPath>,
        _query: types::ReposListCommentsForCommitQuery,
    ) -> types::ReposListCommentsForCommitResponse {
        unimplemented!()
    }

    async fn repos_create_commit_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateCommitCommentPath>,
        _body: types::ReposCreateCommitComment,
    ) -> types::ReposCreateCommitCommentResponse {
        unimplemented!()
    }

    async fn repos_list_pull_requests_associated_with_commit(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListPullRequestsAssociatedWithCommitPath>,
        _query: types::ReposListPullRequestsAssociatedWithCommitQuery,
    ) -> types::ReposListPullRequestsAssociatedWithCommitResponse {
        unimplemented!()
    }

    async fn repos_get_commit(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCommitPath>,
        _query: types::ReposGetCommitQuery,
        _accept: types::Accept,
    ) -> types::ReposGetCommitResponse {
        unimplemented!()
    }

    async fn checks_list_for_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksListForRefPath>,
        _query: types::ChecksListForRefQuery,
    ) -> types::ChecksListForRefResponse {
        unimplemented!()
    }

    async fn checks_list_suites_for_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ChecksListSuitesForRefPath>,
        _query: types::ChecksListSuitesForRefQuery,
    ) -> types::ChecksListSuitesForRefResponse {
        unimplemented!()
    }

    async fn repos_get_combined_status_for_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCombinedStatusForRefPath>,
        _query: types::ReposGetCombinedStatusForRefQuery,
    ) -> types::ReposGetCombinedStatusForRefResponse {
        unimplemented!()
    }

    async fn repos_list_commit_statuses_for_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListCommitStatusesForRefPath>,
        _query: types::ReposListCommitStatusesForRefQuery,
    ) -> types::ReposListCommitStatusesForRefResponse {
        unimplemented!()
    }

    async fn repos_get_community_profile_metrics(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCommunityProfileMetricsPath>,
    ) -> Result<types::CommunityProfile, StatusCode> {
        unimplemented!()
    }

    async fn repos_compare_commits(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCompareCommitsPath>,
        _query: types::ReposCompareCommitsQuery,
        _accept: types::Accept,
    ) -> types::ReposCompareCommitsResponse {
        unimplemented!()
    }

    async fn repos_delete_file(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteFilePath>,
        _body: types::ReposDeleteFile,
    ) -> types::ReposDeleteFileResponse {
        unimplemented!()
    }

    async fn repos_get_content(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetContentPath>,
        _query: types::ReposGetContentQuery,
        _accept: types::Accept,
        _body: types::ReposGetContent,
    ) -> types::ReposGetContentResponse {
        unimplemented!()
    }

    async fn repos_create_or_update_file_contents(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateOrUpdateFileContentsPath>,
        _body: types::ReposCreateOrUpdateFileContents,
    ) -> types::ReposCreateOrUpdateFileContentsResponse {
        unimplemented!()
    }

    async fn repos_list_contributors(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListContributorsPath>,
        _query: types::ReposListContributorsQuery,
    ) -> types::ReposListContributorsResponse {
        unimplemented!()
    }

    async fn copilot_get_copilot_cloud_agent_configuration(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotGetCopilotCloudAgentConfigurationPath>,
    ) -> types::CopilotGetCopilotCloudAgentConfigurationResponse {
        unimplemented!()
    }

    async fn copilot_get_repository_code_review_settings(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotGetRepositoryCodeReviewSettingsPath>,
    ) -> types::CopilotGetRepositoryCodeReviewSettingsResponse {
        unimplemented!()
    }

    async fn copilot_update_repository_code_review_settings(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotUpdateRepositoryCodeReviewSettingsPath>,
        _body: types::CopilotUpdateRepositoryCodeReviewSettings,
    ) -> types::CopilotUpdateRepositoryCodeReviewSettingsResponse {
        unimplemented!()
    }

    async fn dependabot_list_alerts_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotListAlertsForRepoPath>,
        _query: types::DependabotListAlertsForRepoQuery,
    ) -> types::DependabotListAlertsForRepoResponse {
        unimplemented!()
    }

    async fn dependabot_get_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotGetAlertPath>,
    ) -> types::DependabotGetAlertResponse {
        unimplemented!()
    }

    async fn dependabot_update_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotUpdateAlertPath>,
        _body: types::DependabotUpdateAlert,
    ) -> types::DependabotUpdateAlertResponse {
        unimplemented!()
    }

    async fn dependabot_get_repository_runner_settings(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotGetRepositoryRunnerSettingsPath>,
    ) -> types::DependabotGetRepositoryRunnerSettingsResponse {
        unimplemented!()
    }

    async fn dependabot_set_repository_runner_settings(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotSetRepositoryRunnerSettingsPath>,
        _body: types::DependabotSetRepositoryRunnerSettings,
    ) -> types::DependabotSetRepositoryRunnerSettingsResponse {
        unimplemented!()
    }

    async fn dependabot_list_repo_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotListRepoSecretsPath>,
        _query: types::DependabotListRepoSecretsQuery,
    ) -> types::DependabotListRepoSecretsResponse {
        unimplemented!()
    }

    async fn dependabot_get_repo_public_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotGetRepoPublicKeyPath>,
    ) -> Result<types::DependabotPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn dependabot_delete_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotDeleteRepoSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn dependabot_get_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotGetRepoSecretPath>,
    ) -> Result<types::DependabotSecret, StatusCode> {
        unimplemented!()
    }

    async fn dependabot_create_or_update_repo_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependabotCreateOrUpdateRepoSecretPath>,
        _body: types::DependabotCreateOrUpdateRepoSecret,
    ) -> types::DependabotCreateOrUpdateRepoSecretResponse {
        unimplemented!()
    }

    async fn dependency_graph_diff_range(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependencyGraphDiffRangePath>,
        _query: types::DependencyGraphDiffRangeQuery,
    ) -> types::DependencyGraphDiffRangeResponse {
        unimplemented!()
    }

    async fn dependency_graph_export_sbom(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependencyGraphExportSbomPath>,
    ) -> types::DependencyGraphExportSbomResponse {
        unimplemented!()
    }

    async fn dependency_graph_fetch_sbom_report(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependencyGraphFetchSbomReportPath>,
    ) -> types::DependencyGraphFetchSbomReportResponse {
        unimplemented!()
    }

    async fn dependency_graph_generate_sbom_report(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependencyGraphGenerateSbomReportPath>,
    ) -> types::DependencyGraphGenerateSbomReportResponse {
        unimplemented!()
    }

    async fn dependency_graph_create_repository_snapshot(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::DependencyGraphCreateRepositorySnapshotPath>,
        _body: types::DependencyGraphCreateRepositorySnapshot,
    ) -> types::DependencyGraphCreateRepositorySnapshotResponse {
        unimplemented!()
    }

    async fn repos_list_deployments(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListDeploymentsPath>,
        _query: types::ReposListDeploymentsQuery,
    ) -> types::ReposListDeploymentsResponse {
        unimplemented!()
    }

    async fn repos_create_deployment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateDeploymentPath>,
        _body: types::ReposCreateDeployment,
    ) -> types::ReposCreateDeploymentResponse {
        unimplemented!()
    }

    async fn repos_delete_deployment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteDeploymentPath>,
    ) -> types::ReposDeleteDeploymentResponse {
        unimplemented!()
    }

    async fn repos_get_deployment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetDeploymentPath>,
    ) -> types::ReposGetDeploymentResponse {
        unimplemented!()
    }

    async fn repos_list_deployment_statuses(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListDeploymentStatusesPath>,
        _query: types::ReposListDeploymentStatusesQuery,
    ) -> types::ReposListDeploymentStatusesResponse {
        unimplemented!()
    }

    async fn repos_create_deployment_status(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateDeploymentStatusPath>,
        _body: types::ReposCreateDeploymentStatus,
    ) -> types::ReposCreateDeploymentStatusResponse {
        unimplemented!()
    }

    async fn repos_get_deployment_status(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetDeploymentStatusPath>,
    ) -> types::ReposGetDeploymentStatusResponse {
        unimplemented!()
    }

    async fn repos_create_dispatch_event(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateDispatchEventPath>,
        _body: types::ReposCreateDispatchEvent,
    ) -> types::ReposCreateDispatchEventResponse {
        unimplemented!()
    }

    async fn repos_get_all_environments(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAllEnvironmentsPath>,
        _query: types::ReposGetAllEnvironmentsQuery,
    ) -> Result<types::ReposGetAllEnvironmentsStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_delete_an_environment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteAnEnvironmentPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_environment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetEnvironmentPath>,
    ) -> Result<types::Environment, StatusCode> {
        unimplemented!()
    }

    async fn repos_create_or_update_environment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateOrUpdateEnvironmentPath>,
        _body: types::ReposCreateOrUpdateEnvironment,
    ) -> types::ReposCreateOrUpdateEnvironmentResponse {
        unimplemented!()
    }

    async fn repos_list_deployment_branch_policies(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListDeploymentBranchPoliciesPath>,
        _query: types::ReposListDeploymentBranchPoliciesQuery,
    ) -> Result<types::ReposListDeploymentBranchPoliciesStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_create_deployment_branch_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateDeploymentBranchPolicyPath>,
        _body: types::ReposCreateDeploymentBranchPolicy,
    ) -> types::ReposCreateDeploymentBranchPolicyResponse {
        unimplemented!()
    }

    async fn repos_delete_deployment_branch_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteDeploymentBranchPolicyPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_deployment_branch_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetDeploymentBranchPolicyPath>,
    ) -> Result<types::DeploymentBranchPolicy, StatusCode> {
        unimplemented!()
    }

    async fn repos_update_deployment_branch_policy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateDeploymentBranchPolicyPath>,
        _body: types::ReposUpdateDeploymentBranchPolicy,
    ) -> Result<types::DeploymentBranchPolicy, StatusCode> {
        unimplemented!()
    }

    async fn repos_get_all_deployment_protection_rules(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAllDeploymentProtectionRulesPath>,
    ) -> Result<types::ReposGetAllDeploymentProtectionRulesStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_create_deployment_protection_rule(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateDeploymentProtectionRulePath>,
        _body: types::ReposCreateDeploymentProtectionRule,
    ) -> types::ReposCreateDeploymentProtectionRuleResponse {
        unimplemented!()
    }

    async fn repos_list_custom_deployment_rule_integrations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListCustomDeploymentRuleIntegrationsPath>,
        _query: types::ReposListCustomDeploymentRuleIntegrationsQuery,
    ) -> Result<types::ReposListCustomDeploymentRuleIntegrationsStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_disable_deployment_protection_rule(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDisableDeploymentProtectionRulePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_custom_deployment_protection_rule(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCustomDeploymentProtectionRulePath>,
    ) -> Result<types::DeploymentProtectionRule, StatusCode> {
        unimplemented!()
    }

    async fn actions_list_environment_secrets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListEnvironmentSecretsPath>,
        _query: types::ActionsListEnvironmentSecretsQuery,
    ) -> types::ActionsListEnvironmentSecretsResponse {
        unimplemented!()
    }

    async fn actions_get_environment_public_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetEnvironmentPublicKeyPath>,
    ) -> Result<types::ActionsPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_environment_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteEnvironmentSecretPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_environment_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetEnvironmentSecretPath>,
    ) -> Result<types::ActionsSecret, StatusCode> {
        unimplemented!()
    }

    async fn actions_create_or_update_environment_secret(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateOrUpdateEnvironmentSecretPath>,
        _body: types::ActionsCreateOrUpdateEnvironmentSecret,
    ) -> types::ActionsCreateOrUpdateEnvironmentSecretResponse {
        unimplemented!()
    }

    async fn actions_list_environment_variables(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsListEnvironmentVariablesPath>,
        _query: types::ActionsListEnvironmentVariablesQuery,
    ) -> types::ActionsListEnvironmentVariablesResponse {
        unimplemented!()
    }

    async fn actions_create_environment_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsCreateEnvironmentVariablePath>,
        _body: types::ActionsCreateEnvironmentVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_delete_environment_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsDeleteEnvironmentVariablePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn actions_get_environment_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsGetEnvironmentVariablePath>,
    ) -> Result<types::ActionsVariable, StatusCode> {
        unimplemented!()
    }

    async fn actions_update_environment_variable(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActionsUpdateEnvironmentVariablePath>,
        _body: types::ActionsUpdateEnvironmentVariable,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn activity_list_repo_events(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityListRepoEventsPath>,
        _query: types::ActivityListRepoEventsQuery,
    ) -> Result<types::ActivityListRepoEventsBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_forks(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListForksPath>,
        _query: types::ReposListForksQuery,
    ) -> types::ReposListForksResponse {
        unimplemented!()
    }

    async fn repos_create_fork(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateForkPath>,
        _body: types::ReposCreateFork,
    ) -> types::ReposCreateForkResponse {
        unimplemented!()
    }

    async fn git_create_blob(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitCreateBlobPath>,
        _body: types::GitCreateBlob,
    ) -> types::GitCreateBlobResponse {
        unimplemented!()
    }

    async fn git_get_blob(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitGetBlobPath>,
    ) -> types::GitGetBlobResponse {
        unimplemented!()
    }

    async fn git_create_commit(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitCreateCommitPath>,
        _body: types::GitCreateCommit,
    ) -> types::GitCreateCommitResponse {
        unimplemented!()
    }

    async fn git_get_commit(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitGetCommitPath>,
    ) -> types::GitGetCommitResponse {
        unimplemented!()
    }

    async fn git_list_matching_refs(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitListMatchingRefsPath>,
    ) -> types::GitListMatchingRefsResponse {
        unimplemented!()
    }

    async fn git_get_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitGetRefPath>,
    ) -> types::GitGetRefResponse {
        unimplemented!()
    }

    async fn git_create_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitCreateRefPath>,
        _body: types::GitCreateRef,
    ) -> types::GitCreateRefResponse {
        unimplemented!()
    }

    async fn git_delete_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitDeleteRefPath>,
    ) -> types::GitDeleteRefResponse {
        unimplemented!()
    }

    async fn git_update_ref(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitUpdateRefPath>,
        _body: types::GitUpdateRef,
    ) -> types::GitUpdateRefResponse {
        unimplemented!()
    }

    async fn git_create_tag(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitCreateTagPath>,
        _body: types::GitCreateTag,
    ) -> types::GitCreateTagResponse {
        unimplemented!()
    }

    async fn git_get_tag(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitGetTagPath>,
    ) -> types::GitGetTagResponse {
        unimplemented!()
    }

    async fn git_create_tree(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitCreateTreePath>,
        _body: types::GitCreateTree,
    ) -> types::GitCreateTreeResponse {
        unimplemented!()
    }

    async fn git_get_tree(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::GitGetTreePath>,
        _query: types::GitGetTreeQuery,
    ) -> types::GitGetTreeResponse {
        unimplemented!()
    }

    async fn repos_get_hash_algorithm(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetHashAlgorithmPath>,
    ) -> types::ReposGetHashAlgorithmResponse {
        unimplemented!()
    }

    async fn repos_list_webhooks(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListWebhooksPath>,
        _query: types::ReposListWebhooksQuery,
    ) -> types::ReposListWebhooksResponse {
        unimplemented!()
    }

    async fn repos_create_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateWebhookPath>,
        _body: types::ReposCreateWebhook,
    ) -> types::ReposCreateWebhookResponse {
        unimplemented!()
    }

    async fn repos_delete_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteWebhookPath>,
    ) -> types::ReposDeleteWebhookResponse {
        unimplemented!()
    }

    async fn repos_get_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetWebhookPath>,
    ) -> types::ReposGetWebhookResponse {
        unimplemented!()
    }

    async fn repos_update_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateWebhookPath>,
        _body: types::ReposUpdateWebhook,
    ) -> types::ReposUpdateWebhookResponse {
        unimplemented!()
    }

    async fn repos_get_webhook_config_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetWebhookConfigForRepoPath>,
    ) -> Result<types::WebhookConfig, StatusCode> {
        unimplemented!()
    }

    async fn repos_update_webhook_config_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateWebhookConfigForRepoPath>,
        _body: types::ReposUpdateWebhookConfigForRepo,
    ) -> Result<types::WebhookConfig, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_webhook_deliveries(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListWebhookDeliveriesPath>,
        _query: types::ReposListWebhookDeliveriesQuery,
    ) -> types::ReposListWebhookDeliveriesResponse {
        unimplemented!()
    }

    async fn repos_get_webhook_delivery(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetWebhookDeliveryPath>,
    ) -> types::ReposGetWebhookDeliveryResponse {
        unimplemented!()
    }

    async fn repos_redeliver_webhook_delivery(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRedeliverWebhookDeliveryPath>,
    ) -> types::ReposRedeliverWebhookDeliveryResponse {
        unimplemented!()
    }

    async fn repos_ping_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposPingWebhookPath>,
    ) -> types::ReposPingWebhookResponse {
        unimplemented!()
    }

    async fn repos_test_push_webhook(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposTestPushWebhookPath>,
    ) -> types::ReposTestPushWebhookResponse {
        unimplemented!()
    }

    async fn repos_disable_immutable_releases(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDisableImmutableReleasesPath>,
    ) -> types::ReposDisableImmutableReleasesResponse {
        unimplemented!()
    }

    async fn repos_check_immutable_releases(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCheckImmutableReleasesPath>,
    ) -> Result<types::CheckImmutableReleases, StatusCode> {
        unimplemented!()
    }

    async fn repos_enable_immutable_releases(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposEnableImmutableReleasesPath>,
    ) -> types::ReposEnableImmutableReleasesResponse {
        unimplemented!()
    }

    async fn migrations_cancel_import(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsCancelImportPath>,
    ) -> types::MigrationsCancelImportResponse {
        unimplemented!()
    }

    async fn migrations_get_import_status(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsGetImportStatusPath>,
    ) -> types::MigrationsGetImportStatusResponse {
        unimplemented!()
    }

    async fn migrations_update_import(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsUpdateImportPath>,
        _body: types::MigrationsUpdateImport,
    ) -> types::MigrationsUpdateImportResponse {
        unimplemented!()
    }

    async fn migrations_start_import(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsStartImportPath>,
        _body: types::MigrationsStartImport,
    ) -> types::MigrationsStartImportResponse {
        unimplemented!()
    }

    async fn migrations_get_commit_authors(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsGetCommitAuthorsPath>,
        _query: types::MigrationsGetCommitAuthorsQuery,
    ) -> types::MigrationsGetCommitAuthorsResponse {
        unimplemented!()
    }

    async fn migrations_map_commit_author(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsMapCommitAuthorPath>,
        _body: types::MigrationsMapCommitAuthor,
    ) -> types::MigrationsMapCommitAuthorResponse {
        unimplemented!()
    }

    async fn migrations_get_large_files(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsGetLargeFilesPath>,
    ) -> types::MigrationsGetLargeFilesResponse {
        unimplemented!()
    }

    async fn migrations_set_lfs_preference(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsSetLfsPreferencePath>,
        _body: types::MigrationsSetLfsPreference,
    ) -> types::MigrationsSetLfsPreferenceResponse {
        unimplemented!()
    }

    async fn apps_get_repo_installation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AppsGetRepoInstallationPath>,
    ) -> types::AppsGetRepoInstallationResponse {
        unimplemented!()
    }

    async fn interactions_remove_restrictions_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsRemoveRestrictionsForRepoPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn interactions_get_restrictions_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsGetRestrictionsForRepoPath>,
    ) -> Result<types::InteractionsGetRestrictionsForRepoBody, StatusCode> {
        unimplemented!()
    }

    async fn interactions_set_restrictions_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsSetRestrictionsForRepoPath>,
        _body: types::InteractionsSetRestrictionsForRepo,
    ) -> Result<types::InteractionLimitResponse, StatusCode> {
        unimplemented!()
    }

    async fn interactions_remove_pull_request_bypass_list_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsRemovePullRequestBypassListForRepoPath>,
        _body: types::InteractionsRemovePullRequestBypassListForRepo,
    ) -> types::InteractionsRemovePullRequestBypassListForRepoResponse {
        unimplemented!()
    }

    async fn interactions_get_pull_request_bypass_list_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsGetPullRequestBypassListForRepoPath>,
    ) -> types::InteractionsGetPullRequestBypassListForRepoResponse {
        unimplemented!()
    }

    async fn interactions_set_pull_request_bypass_list_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsSetPullRequestBypassListForRepoPath>,
        _body: types::InteractionsSetPullRequestBypassListForRepo,
    ) -> types::InteractionsSetPullRequestBypassListForRepoResponse {
        unimplemented!()
    }

    async fn interactions_get_pull_request_creation_cap_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsGetPullRequestCreationCapForRepoPath>,
    ) -> types::InteractionsGetPullRequestCreationCapForRepoResponse {
        unimplemented!()
    }

    async fn interactions_update_pull_request_creation_cap_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::InteractionsUpdatePullRequestCreationCapForRepoPath>,
        _body: types::InteractionsUpdatePullRequestCreationCapForRepo,
    ) -> types::InteractionsUpdatePullRequestCreationCapForRepoResponse {
        unimplemented!()
    }

    async fn repos_list_invitations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListInvitationsPath>,
        _query: types::ReposListInvitationsQuery,
    ) -> types::ReposListInvitationsResponse {
        unimplemented!()
    }

    async fn repos_delete_invitation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteInvitationPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_update_invitation(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateInvitationPath>,
        _body: types::ReposUpdateInvitation,
    ) -> Result<types::RepositoryInvitation, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_issue_types(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListIssueTypesPath>,
    ) -> types::ReposListIssueTypesResponse {
        unimplemented!()
    }

    async fn issues_list_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListForRepoPath>,
        _query: types::IssuesListForRepoQuery,
    ) -> types::IssuesListForRepoResponse {
        unimplemented!()
    }

    async fn issues_create(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCreatePath>,
        _body: types::IssuesCreate,
    ) -> types::IssuesCreateResponse {
        unimplemented!()
    }

    async fn issues_list_comments_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListCommentsForRepoPath>,
        _query: types::IssuesListCommentsForRepoQuery,
    ) -> types::IssuesListCommentsForRepoResponse {
        unimplemented!()
    }

    async fn issues_delete_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesDeleteCommentPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn issues_get_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetCommentPath>,
    ) -> types::IssuesGetCommentResponse {
        unimplemented!()
    }

    async fn issues_update_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUpdateCommentPath>,
        _body: types::IssuesUpdateComment,
    ) -> types::IssuesUpdateCommentResponse {
        unimplemented!()
    }

    async fn issues_unpin_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUnpinCommentPath>,
    ) -> types::IssuesUnpinCommentResponse {
        unimplemented!()
    }

    async fn issues_pin_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesPinCommentPath>,
    ) -> types::IssuesPinCommentResponse {
        unimplemented!()
    }

    async fn reactions_list_for_issue_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsListForIssueCommentPath>,
        _query: types::ReactionsListForIssueCommentQuery,
    ) -> types::ReactionsListForIssueCommentResponse {
        unimplemented!()
    }

    async fn reactions_create_for_issue_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsCreateForIssueCommentPath>,
        _body: types::ReactionsCreateForIssueComment,
    ) -> types::ReactionsCreateForIssueCommentResponse {
        unimplemented!()
    }

    async fn reactions_delete_for_issue_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsDeleteForIssueCommentPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn issues_list_events_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListEventsForRepoPath>,
        _query: types::IssuesListEventsForRepoQuery,
    ) -> types::IssuesListEventsForRepoResponse {
        unimplemented!()
    }

    async fn issues_get_event(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetEventPath>,
    ) -> types::IssuesGetEventResponse {
        unimplemented!()
    }

    async fn issues_get(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetPath>,
    ) -> types::IssuesGetResponse {
        unimplemented!()
    }

    async fn issues_update(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUpdatePath>,
        _body: types::IssuesUpdate,
    ) -> types::IssuesUpdateResponse {
        unimplemented!()
    }

    async fn issues_list_issue_artifacts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListIssueArtifactsPath>,
        _query: types::IssuesListIssueArtifactsQuery,
    ) -> types::IssuesListIssueArtifactsResponse {
        unimplemented!()
    }

    async fn issues_create_issue_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCreateIssueArtifactPath>,
        _body: types::IssuesCreateIssueArtifact,
    ) -> types::IssuesCreateIssueArtifactResponse {
        unimplemented!()
    }

    async fn issues_delete_issue_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesDeleteIssueArtifactPath>,
    ) -> types::IssuesDeleteIssueArtifactResponse {
        unimplemented!()
    }

    async fn issues_get_issue_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetIssueArtifactPath>,
        _query: types::IssuesGetIssueArtifactQuery,
    ) -> types::IssuesGetIssueArtifactResponse {
        unimplemented!()
    }

    async fn issues_update_issue_artifact(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUpdateIssueArtifactPath>,
        _body: types::IssuesUpdateIssueArtifact,
    ) -> types::IssuesUpdateIssueArtifactResponse {
        unimplemented!()
    }

    async fn issues_remove_assignees(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesRemoveAssigneesPath>,
        _body: types::IssuesRemoveAssignees,
    ) -> Result<types::Issue, StatusCode> {
        unimplemented!()
    }

    async fn issues_add_assignees(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesAddAssigneesPath>,
        _body: types::IssuesAddAssignees,
    ) -> types::IssuesAddAssigneesResponse {
        unimplemented!()
    }

    async fn issues_check_user_can_be_assigned_to_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCheckUserCanBeAssignedToIssuePath>,
    ) -> types::IssuesCheckUserCanBeAssignedToIssueResponse {
        unimplemented!()
    }

    async fn issues_list_comments(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListCommentsPath>,
        _query: types::IssuesListCommentsQuery,
    ) -> types::IssuesListCommentsResponse {
        unimplemented!()
    }

    async fn issues_create_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCreateCommentPath>,
        _body: types::IssuesCreateComment,
    ) -> types::IssuesCreateCommentResponse {
        unimplemented!()
    }

    async fn issues_list_dependencies_blocked_by(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListDependenciesBlockedByPath>,
        _query: types::IssuesListDependenciesBlockedByQuery,
    ) -> types::IssuesListDependenciesBlockedByResponse {
        unimplemented!()
    }

    async fn issues_add_blocked_by_dependency(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesAddBlockedByDependencyPath>,
        _body: types::IssuesAddBlockedByDependency,
    ) -> types::IssuesAddBlockedByDependencyResponse {
        unimplemented!()
    }

    async fn issues_remove_dependency_blocked_by(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesRemoveDependencyBlockedByPath>,
    ) -> types::IssuesRemoveDependencyBlockedByResponse {
        unimplemented!()
    }

    async fn issues_list_dependencies_blocking(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListDependenciesBlockingPath>,
        _query: types::IssuesListDependenciesBlockingQuery,
    ) -> types::IssuesListDependenciesBlockingResponse {
        unimplemented!()
    }

    async fn issues_list_events(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListEventsPath>,
        _query: types::IssuesListEventsQuery,
    ) -> types::IssuesListEventsResponse {
        unimplemented!()
    }

    async fn issues_list_issue_field_values_for_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListIssueFieldValuesForIssuePath>,
        _query: types::IssuesListIssueFieldValuesForIssueQuery,
    ) -> types::IssuesListIssueFieldValuesForIssueResponse {
        unimplemented!()
    }

    async fn issues_add_issue_field_values(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesAddIssueFieldValuesPath>,
        _body: types::IssuesAddIssueFieldValues,
    ) -> types::IssuesAddIssueFieldValuesResponse {
        unimplemented!()
    }

    async fn issues_set_issue_field_values(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesSetIssueFieldValuesPath>,
        _body: types::IssuesSetIssueFieldValues,
    ) -> types::IssuesSetIssueFieldValuesResponse {
        unimplemented!()
    }

    async fn issues_delete_issue_field_value(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesDeleteIssueFieldValuePath>,
    ) -> types::IssuesDeleteIssueFieldValueResponse {
        unimplemented!()
    }

    async fn issues_remove_all_labels(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesRemoveAllLabelsPath>,
    ) -> types::IssuesRemoveAllLabelsResponse {
        unimplemented!()
    }

    async fn issues_list_labels_on_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListLabelsOnIssuePath>,
        _query: types::IssuesListLabelsOnIssueQuery,
    ) -> types::IssuesListLabelsOnIssueResponse {
        unimplemented!()
    }

    async fn issues_add_labels(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesAddLabelsPath>,
        _body: types::IssuesAddLabels,
    ) -> types::IssuesAddLabelsResponse {
        unimplemented!()
    }

    async fn issues_set_labels(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesSetLabelsPath>,
        _body: types::IssuesSetLabels,
    ) -> types::IssuesSetLabelsResponse {
        unimplemented!()
    }

    async fn issues_remove_label(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesRemoveLabelPath>,
    ) -> types::IssuesRemoveLabelResponse {
        unimplemented!()
    }

    async fn issues_unlock(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUnlockPath>,
    ) -> types::IssuesUnlockResponse {
        unimplemented!()
    }

    async fn issues_lock(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesLockPath>,
        _body: types::IssuesLock,
    ) -> types::IssuesLockResponse {
        unimplemented!()
    }

    async fn issues_get_parent(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetParentPath>,
    ) -> types::IssuesGetParentResponse {
        unimplemented!()
    }

    async fn reactions_list_for_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsListForIssuePath>,
        _query: types::ReactionsListForIssueQuery,
    ) -> types::ReactionsListForIssueResponse {
        unimplemented!()
    }

    async fn reactions_create_for_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsCreateForIssuePath>,
        _body: types::ReactionsCreateForIssue,
    ) -> types::ReactionsCreateForIssueResponse {
        unimplemented!()
    }

    async fn reactions_delete_for_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsDeleteForIssuePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn issues_list_relates_to(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListRelatesToPath>,
        _query: types::IssuesListRelatesToQuery,
    ) -> types::IssuesListRelatesToResponse {
        unimplemented!()
    }

    async fn issues_add_relates_to(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesAddRelatesToPath>,
        _body: types::IssuesAddRelatesTo,
    ) -> types::IssuesAddRelatesToResponse {
        unimplemented!()
    }

    async fn issues_remove_relates_to(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesRemoveRelatesToPath>,
    ) -> types::IssuesRemoveRelatesToResponse {
        unimplemented!()
    }

    async fn issues_remove_sub_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesRemoveSubIssuePath>,
        _body: types::IssuesRemoveSubIssue,
    ) -> types::IssuesRemoveSubIssueResponse {
        unimplemented!()
    }

    async fn issues_list_sub_issues(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListSubIssuesPath>,
        _query: types::IssuesListSubIssuesQuery,
    ) -> types::IssuesListSubIssuesResponse {
        unimplemented!()
    }

    async fn issues_add_sub_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesAddSubIssuePath>,
        _body: types::IssuesAddSubIssue,
    ) -> types::IssuesAddSubIssueResponse {
        unimplemented!()
    }

    async fn issues_reprioritize_sub_issue(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesReprioritizeSubIssuePath>,
        _body: types::IssuesReprioritizeSubIssue,
    ) -> types::IssuesReprioritizeSubIssueResponse {
        unimplemented!()
    }

    async fn issues_list_suggestions(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListSuggestionsPath>,
        _query: types::IssuesListSuggestionsQuery,
    ) -> types::IssuesListSuggestionsResponse {
        unimplemented!()
    }

    async fn issues_approve_suggestion(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesApproveSuggestionPath>,
    ) -> types::IssuesApproveSuggestionResponse {
        unimplemented!()
    }

    async fn issues_dismiss_suggestion(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesDismissSuggestionPath>,
    ) -> types::IssuesDismissSuggestionResponse {
        unimplemented!()
    }

    async fn issues_list_events_for_timeline(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListEventsForTimelinePath>,
        _query: types::IssuesListEventsForTimelineQuery,
    ) -> types::IssuesListEventsForTimelineResponse {
        unimplemented!()
    }

    async fn repos_list_deploy_keys(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListDeployKeysPath>,
        _query: types::ReposListDeployKeysQuery,
    ) -> types::ReposListDeployKeysResponse {
        unimplemented!()
    }

    async fn repos_create_deploy_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateDeployKeyPath>,
        _body: types::ReposCreateDeployKey,
    ) -> types::ReposCreateDeployKeyResponse {
        unimplemented!()
    }

    async fn repos_delete_deploy_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteDeployKeyPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_deploy_key(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetDeployKeyPath>,
    ) -> types::ReposGetDeployKeyResponse {
        unimplemented!()
    }

    async fn issues_list_labels_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListLabelsForRepoPath>,
        _query: types::IssuesListLabelsForRepoQuery,
    ) -> types::IssuesListLabelsForRepoResponse {
        unimplemented!()
    }

    async fn issues_create_label(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCreateLabelPath>,
        _body: types::IssuesCreateLabel,
    ) -> types::IssuesCreateLabelResponse {
        unimplemented!()
    }

    async fn issues_delete_label(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesDeleteLabelPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn issues_get_label(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetLabelPath>,
    ) -> types::IssuesGetLabelResponse {
        unimplemented!()
    }

    async fn issues_update_label(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUpdateLabelPath>,
        _body: types::IssuesUpdateLabel,
    ) -> Result<types::Label, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_languages(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListLanguagesPath>,
    ) -> Result<Self::ReposListLanguagesBody, StatusCode> {
        unimplemented!()
    }

    async fn licenses_get_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::LicensesGetForRepoPath>,
        _query: types::LicensesGetForRepoQuery,
    ) -> types::LicensesGetForRepoResponse {
        unimplemented!()
    }

    async fn repos_merge_upstream(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposMergeUpstreamPath>,
        _body: types::ReposMergeUpstream,
    ) -> Result<types::MergedUpstream, StatusCode> {
        unimplemented!()
    }

    async fn repos_merge(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposMergePath>,
        _body: types::ReposMerge,
    ) -> types::ReposMergeResponse {
        unimplemented!()
    }

    async fn issues_list_milestones(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListMilestonesPath>,
        _query: types::IssuesListMilestonesQuery,
    ) -> types::IssuesListMilestonesResponse {
        unimplemented!()
    }

    async fn issues_create_milestone(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesCreateMilestonePath>,
        _body: types::IssuesCreateMilestone,
    ) -> types::IssuesCreateMilestoneResponse {
        unimplemented!()
    }

    async fn issues_delete_milestone(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesDeleteMilestonePath>,
    ) -> types::IssuesDeleteMilestoneResponse {
        unimplemented!()
    }

    async fn issues_get_milestone(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesGetMilestonePath>,
    ) -> types::IssuesGetMilestoneResponse {
        unimplemented!()
    }

    async fn issues_update_milestone(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesUpdateMilestonePath>,
        _body: types::IssuesUpdateMilestone,
    ) -> Result<types::Milestone, StatusCode> {
        unimplemented!()
    }

    async fn issues_list_labels_for_milestone(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::IssuesListLabelsForMilestonePath>,
        _query: types::IssuesListLabelsForMilestoneQuery,
    ) -> types::IssuesListLabelsForMilestoneResponse {
        unimplemented!()
    }

    async fn activity_list_repo_notifications_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityListRepoNotificationsForAuthenticatedUserPath>,
        _query: types::ActivityListRepoNotificationsForAuthenticatedUserQuery,
    ) -> types::ActivityListRepoNotificationsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_mark_repo_notifications_as_read(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityMarkRepoNotificationsAsReadPath>,
        _body: types::ActivityMarkRepoNotificationsAsRead,
    ) -> types::ActivityMarkRepoNotificationsAsReadResponse {
        unimplemented!()
    }

    async fn repos_delete_pages_site(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeletePagesSitePath>,
    ) -> types::ReposDeletePagesSiteResponse {
        unimplemented!()
    }

    async fn repos_get_pages(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPagesPath>,
    ) -> types::ReposGetPagesResponse {
        unimplemented!()
    }

    async fn repos_create_pages_site(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreatePagesSitePath>,
        _body: types::ReposCreatePagesSite,
    ) -> types::ReposCreatePagesSiteResponse {
        unimplemented!()
    }

    async fn repos_update_information_about_pages_site(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateInformationAboutPagesSitePath>,
        _body: types::ReposUpdateInformationAboutPagesSite,
    ) -> types::ReposUpdateInformationAboutPagesSiteResponse {
        unimplemented!()
    }

    async fn repos_list_pages_builds(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListPagesBuildsPath>,
        _query: types::ReposListPagesBuildsQuery,
    ) -> types::ReposListPagesBuildsResponse {
        unimplemented!()
    }

    async fn repos_request_pages_build(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposRequestPagesBuildPath>,
    ) -> types::ReposRequestPagesBuildResponse {
        unimplemented!()
    }

    async fn repos_get_latest_pages_build(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetLatestPagesBuildPath>,
    ) -> Result<types::PageBuild, StatusCode> {
        unimplemented!()
    }

    async fn repos_get_pages_build(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPagesBuildPath>,
    ) -> Result<types::PageBuild, StatusCode> {
        unimplemented!()
    }

    async fn repos_create_pages_deployment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreatePagesDeploymentPath>,
        _body: types::ReposCreatePagesDeployment,
    ) -> types::ReposCreatePagesDeploymentResponse {
        unimplemented!()
    }

    async fn repos_get_pages_deployment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPagesDeploymentPath>,
    ) -> types::ReposGetPagesDeploymentResponse {
        unimplemented!()
    }

    async fn repos_cancel_pages_deployment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCancelPagesDeploymentPath>,
    ) -> types::ReposCancelPagesDeploymentResponse {
        unimplemented!()
    }

    async fn repos_get_pages_health_check(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPagesHealthCheckPath>,
    ) -> types::ReposGetPagesHealthCheckResponse {
        unimplemented!()
    }

    async fn repos_list_planning_statuses(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListPlanningStatusesPath>,
    ) -> types::ReposListPlanningStatusesResponse {
        unimplemented!()
    }

    async fn repos_disable_private_vulnerability_reporting(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDisablePrivateVulnerabilityReportingPath>,
    ) -> types::ReposDisablePrivateVulnerabilityReportingResponse {
        unimplemented!()
    }

    async fn repos_check_private_vulnerability_reporting(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCheckPrivateVulnerabilityReportingPath>,
    ) -> types::ReposCheckPrivateVulnerabilityReportingResponse {
        unimplemented!()
    }

    async fn repos_enable_private_vulnerability_reporting(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposEnablePrivateVulnerabilityReportingPath>,
    ) -> types::ReposEnablePrivateVulnerabilityReportingResponse {
        unimplemented!()
    }

    async fn repos_custom_properties_for_repos_get_repository_values(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCustomPropertiesForReposGetRepositoryValuesPath>,
    ) -> types::ReposCustomPropertiesForReposGetRepositoryValuesResponse {
        unimplemented!()
    }

    async fn repos_custom_properties_for_repos_create_or_update_repository_values(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::ReposCustomPropertiesForReposCreateOrUpdateRepositoryValuesPath,
        >,
        _body: types::ReposCustomPropertiesForReposCreateOrUpdateRepositoryValues,
    ) -> types::ReposCustomPropertiesForReposCreateOrUpdateRepositoryValuesResponse {
        unimplemented!()
    }

    async fn pulls_list(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListPath>,
        _query: types::PullsListQuery,
    ) -> types::PullsListResponse {
        unimplemented!()
    }

    async fn pulls_create(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsCreatePath>,
        _body: types::PullsCreate,
    ) -> types::PullsCreateResponse {
        unimplemented!()
    }

    async fn pulls_list_review_comments_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListReviewCommentsForRepoPath>,
        _query: types::PullsListReviewCommentsForRepoQuery,
    ) -> types::PullsListReviewCommentsForRepoResponse {
        unimplemented!()
    }

    async fn pulls_delete_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsDeleteReviewCommentPath>,
    ) -> types::PullsDeleteReviewCommentResponse {
        unimplemented!()
    }

    async fn pulls_get_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsGetReviewCommentPath>,
    ) -> types::PullsGetReviewCommentResponse {
        unimplemented!()
    }

    async fn pulls_update_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsUpdateReviewCommentPath>,
        _body: types::PullsUpdateReviewComment,
    ) -> Result<types::PullRequestReviewComment, StatusCode> {
        unimplemented!()
    }

    async fn reactions_list_for_pull_request_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsListForPullRequestReviewCommentPath>,
        _query: types::ReactionsListForPullRequestReviewCommentQuery,
    ) -> types::ReactionsListForPullRequestReviewCommentResponse {
        unimplemented!()
    }

    async fn reactions_create_for_pull_request_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsCreateForPullRequestReviewCommentPath>,
        _body: types::ReactionsCreateForPullRequestReviewComment,
    ) -> types::ReactionsCreateForPullRequestReviewCommentResponse {
        unimplemented!()
    }

    async fn reactions_delete_for_pull_request_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsDeleteForPullRequestCommentPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn pulls_get(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsGetPath>,
    ) -> types::PullsGetResponse {
        unimplemented!()
    }

    async fn pulls_update(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsUpdatePath>,
        _body: types::PullsUpdate,
    ) -> types::PullsUpdateResponse {
        unimplemented!()
    }

    async fn codespaces_create_with_pr_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesCreateWithPrForAuthenticatedUserPath>,
        _body: types::CodespacesCreateWithPrForAuthenticatedUser,
    ) -> types::CodespacesCreateWithPrForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn pulls_list_review_comments(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListReviewCommentsPath>,
        _query: types::PullsListReviewCommentsQuery,
    ) -> types::PullsListReviewCommentsResponse {
        unimplemented!()
    }

    async fn pulls_create_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsCreateReviewCommentPath>,
        _body: types::PullsCreateReviewComment,
    ) -> types::PullsCreateReviewCommentResponse {
        unimplemented!()
    }

    async fn pulls_create_reply_for_review_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsCreateReplyForReviewCommentPath>,
        _body: types::PullsCreateReplyForReviewComment,
    ) -> types::PullsCreateReplyForReviewCommentResponse {
        unimplemented!()
    }

    async fn pulls_list_commits(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListCommitsPath>,
        _query: types::PullsListCommitsQuery,
    ) -> types::PullsListCommitsResponse {
        unimplemented!()
    }

    async fn pulls_request_copilot_code_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsRequestCopilotCodeReviewPath>,
        _body: types::PullsRequestCopilotCodeReview,
    ) -> types::PullsRequestCopilotCodeReviewResponse {
        unimplemented!()
    }

    async fn pulls_list_files(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListFilesPath>,
        _query: types::PullsListFilesQuery,
    ) -> types::PullsListFilesResponse {
        unimplemented!()
    }

    async fn pulls_check_if_merged(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsCheckIfMergedPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn pulls_merge(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsMergePath>,
        _body: types::PullsMerge,
    ) -> types::PullsMergeResponse {
        unimplemented!()
    }

    async fn pulls_merge_async(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsMergeAsyncPath>,
        _body: types::PullsMergeAsync,
    ) -> types::PullsMergeAsyncResponse {
        unimplemented!()
    }

    async fn pulls_get_merge_async_result(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsGetMergeAsyncResultPath>,
    ) -> types::PullsGetMergeAsyncResultResponse {
        unimplemented!()
    }

    async fn pulls_remove_requested_reviewers(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsRemoveRequestedReviewersPath>,
        _body: types::PullsRemoveRequestedReviewers,
    ) -> types::PullsRemoveRequestedReviewersResponse {
        unimplemented!()
    }

    async fn pulls_list_requested_reviewers(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListRequestedReviewersPath>,
    ) -> types::PullsListRequestedReviewersResponse {
        unimplemented!()
    }

    async fn pulls_request_reviewers(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsRequestReviewersPath>,
        _body: types::PullsRequestReviewers,
    ) -> types::PullsRequestReviewersResponse {
        unimplemented!()
    }

    async fn pulls_rerequest_reviewers(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsRerequestReviewersPath>,
        _body: types::PullsRerequestReviewers,
    ) -> types::PullsRerequestReviewersResponse {
        unimplemented!()
    }

    async fn pulls_list_reviews(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListReviewsPath>,
        _query: types::PullsListReviewsQuery,
    ) -> types::PullsListReviewsResponse {
        unimplemented!()
    }

    async fn pulls_create_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsCreateReviewPath>,
        _body: types::PullsCreateReview,
    ) -> types::PullsCreateReviewResponse {
        unimplemented!()
    }

    async fn pulls_delete_pending_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsDeletePendingReviewPath>,
    ) -> types::PullsDeletePendingReviewResponse {
        unimplemented!()
    }

    async fn pulls_get_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsGetReviewPath>,
    ) -> types::PullsGetReviewResponse {
        unimplemented!()
    }

    async fn pulls_update_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsUpdateReviewPath>,
        _body: types::PullsUpdateReview,
    ) -> types::PullsUpdateReviewResponse {
        unimplemented!()
    }

    async fn pulls_list_comments_for_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsListCommentsForReviewPath>,
        _query: types::PullsListCommentsForReviewQuery,
    ) -> types::PullsListCommentsForReviewResponse {
        unimplemented!()
    }

    async fn pulls_dismiss_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsDismissReviewPath>,
        _body: types::PullsDismissReview,
    ) -> types::PullsDismissReviewResponse {
        unimplemented!()
    }

    async fn pulls_submit_review(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsSubmitReviewPath>,
        _body: types::PullsSubmitReview,
    ) -> types::PullsSubmitReviewResponse {
        unimplemented!()
    }

    async fn pulls_update_branch(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullsUpdateBranchPath>,
        _body: types::PullsUpdateBranch,
    ) -> types::PullsUpdateBranchResponse {
        unimplemented!()
    }

    async fn repos_get_readme(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetReadmePath>,
        _query: types::ReposGetReadmeQuery,
    ) -> types::ReposGetReadmeResponse {
        unimplemented!()
    }

    async fn repos_get_readme_in_directory(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetReadmeInDirectoryPath>,
        _query: types::ReposGetReadmeInDirectoryQuery,
    ) -> types::ReposGetReadmeInDirectoryResponse {
        unimplemented!()
    }

    async fn repos_list_releases(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListReleasesPath>,
        _query: types::ReposListReleasesQuery,
    ) -> types::ReposListReleasesResponse {
        unimplemented!()
    }

    async fn repos_create_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateReleasePath>,
        _body: types::ReposCreateRelease,
    ) -> types::ReposCreateReleaseResponse {
        unimplemented!()
    }

    async fn repos_delete_release_asset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteReleaseAssetPath>,
    ) -> types::ReposDeleteReleaseAssetResponse {
        unimplemented!()
    }

    async fn repos_get_release_asset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetReleaseAssetPath>,
    ) -> types::ReposGetReleaseAssetResponse {
        unimplemented!()
    }

    async fn repos_update_release_asset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateReleaseAssetPath>,
        _body: types::ReposUpdateReleaseAsset,
    ) -> Result<types::ReleaseAsset, StatusCode> {
        unimplemented!()
    }

    async fn repos_generate_release_notes(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGenerateReleaseNotesPath>,
        _body: types::ReposGenerateReleaseNotes,
    ) -> types::ReposGenerateReleaseNotesResponse {
        unimplemented!()
    }

    async fn repos_get_latest_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetLatestReleasePath>,
    ) -> types::ReposGetLatestReleaseResponse {
        unimplemented!()
    }

    async fn repos_get_release_by_tag(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetReleaseByTagPath>,
    ) -> types::ReposGetReleaseByTagResponse {
        unimplemented!()
    }

    async fn repos_delete_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteReleasePath>,
    ) -> types::ReposDeleteReleaseResponse {
        unimplemented!()
    }

    async fn repos_get_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetReleasePath>,
    ) -> Result<types::Release, StatusCode> {
        unimplemented!()
    }

    async fn repos_update_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateReleasePath>,
        _body: types::ReposUpdateRelease,
    ) -> types::ReposUpdateReleaseResponse {
        unimplemented!()
    }

    async fn repos_list_release_assets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListReleaseAssetsPath>,
        _query: types::ReposListReleaseAssetsQuery,
    ) -> types::ReposListReleaseAssetsResponse {
        unimplemented!()
    }

    async fn repos_upload_release_asset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUploadReleaseAssetPath>,
        _query: types::ReposUploadReleaseAssetQuery,
        _body: types::ReposUploadReleaseAsset,
    ) -> types::ReposUploadReleaseAssetResponse {
        unimplemented!()
    }

    async fn reactions_list_for_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsListForReleasePath>,
        _query: types::ReactionsListForReleaseQuery,
    ) -> types::ReactionsListForReleaseResponse {
        unimplemented!()
    }

    async fn reactions_create_for_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsCreateForReleasePath>,
        _body: types::ReactionsCreateForRelease,
    ) -> types::ReactionsCreateForReleaseResponse {
        unimplemented!()
    }

    async fn reactions_delete_for_release(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReactionsDeleteForReleasePath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_get_branch_rules(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetBranchRulesPath>,
        _query: types::ReposGetBranchRulesQuery,
    ) -> Result<types::ReposGetBranchRulesBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_get_repo_rulesets(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetRepoRulesetsPath>,
        _query: types::ReposGetRepoRulesetsQuery,
    ) -> types::ReposGetRepoRulesetsResponse {
        unimplemented!()
    }

    async fn repos_create_repo_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateRepoRulesetPath>,
        _body: types::ReposCreateRepoRuleset,
    ) -> types::ReposCreateRepoRulesetResponse {
        unimplemented!()
    }

    async fn repos_get_repo_rule_suites(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetRepoRuleSuitesPath>,
        _query: types::ReposGetRepoRuleSuitesQuery,
    ) -> types::ReposGetRepoRuleSuitesResponse {
        unimplemented!()
    }

    async fn repos_get_repo_rule_suite(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetRepoRuleSuitePath>,
        _query: types::ReposGetRepoRuleSuiteQuery,
    ) -> types::ReposGetRepoRuleSuiteResponse {
        unimplemented!()
    }

    async fn repos_delete_repo_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDeleteRepoRulesetPath>,
    ) -> types::ReposDeleteRepoRulesetResponse {
        unimplemented!()
    }

    async fn repos_get_repo_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetRepoRulesetPath>,
        _query: types::ReposGetRepoRulesetQuery,
    ) -> types::ReposGetRepoRulesetResponse {
        unimplemented!()
    }

    async fn repos_update_repo_ruleset(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposUpdateRepoRulesetPath>,
        _body: types::ReposUpdateRepoRuleset,
    ) -> types::ReposUpdateRepoRulesetResponse {
        unimplemented!()
    }

    async fn repos_get_repo_ruleset_history(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetRepoRulesetHistoryPath>,
        _query: types::ReposGetRepoRulesetHistoryQuery,
    ) -> types::ReposGetRepoRulesetHistoryResponse {
        unimplemented!()
    }

    async fn repos_get_repo_ruleset_version(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetRepoRulesetVersionPath>,
    ) -> types::ReposGetRepoRulesetVersionResponse {
        unimplemented!()
    }

    async fn secret_scanning_list_alerts_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningListAlertsForRepoPath>,
        _query: types::SecretScanningListAlertsForRepoQuery,
    ) -> types::SecretScanningListAlertsForRepoResponse {
        unimplemented!()
    }

    async fn secret_scanning_get_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningGetAlertPath>,
        _query: types::SecretScanningGetAlertQuery,
    ) -> types::SecretScanningGetAlertResponse {
        unimplemented!()
    }

    async fn secret_scanning_update_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningUpdateAlertPath>,
        _body: types::SecretScanningUpdateAlert,
    ) -> types::SecretScanningUpdateAlertResponse {
        unimplemented!()
    }

    async fn secret_scanning_list_locations_for_alert(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningListLocationsForAlertPath>,
        _query: types::SecretScanningListLocationsForAlertQuery,
    ) -> types::SecretScanningListLocationsForAlertResponse {
        unimplemented!()
    }

    async fn secret_scanning_bulk_delete_repo_custom_patterns(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningBulkDeleteRepoCustomPatternsPath>,
        _body: types::SecretScanningBulkDeleteRepoCustomPatterns,
    ) -> types::SecretScanningBulkDeleteRepoCustomPatternsResponse {
        unimplemented!()
    }

    async fn secret_scanning_list_repo_custom_patterns(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningListRepoCustomPatternsPath>,
        _query: types::SecretScanningListRepoCustomPatternsQuery,
    ) -> types::SecretScanningListRepoCustomPatternsResponse {
        unimplemented!()
    }

    async fn secret_scanning_bulk_create_repo_custom_patterns(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningBulkCreateRepoCustomPatternsPath>,
        _body: types::SecretScanningBulkCreateRepoCustomPatterns,
    ) -> types::SecretScanningBulkCreateRepoCustomPatternsResponse {
        unimplemented!()
    }

    async fn secret_scanning_update_repo_custom_pattern(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningUpdateRepoCustomPatternPath>,
        _body: types::SecretScanningUpdateRepoCustomPattern,
    ) -> types::SecretScanningUpdateRepoCustomPatternResponse {
        unimplemented!()
    }

    async fn secret_scanning_create_push_protection_bypass(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningCreatePushProtectionBypassPath>,
        _body: types::SecretScanningCreatePushProtectionBypass,
    ) -> types::SecretScanningCreatePushProtectionBypassResponse {
        unimplemented!()
    }

    async fn secret_scanning_get_scan_history(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecretScanningGetScanHistoryPath>,
    ) -> types::SecretScanningGetScanHistoryResponse {
        unimplemented!()
    }

    async fn security_advisories_list_repository_advisories(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesListRepositoryAdvisoriesPath>,
        _query: types::SecurityAdvisoriesListRepositoryAdvisoriesQuery,
    ) -> types::SecurityAdvisoriesListRepositoryAdvisoriesResponse {
        unimplemented!()
    }

    async fn security_advisories_create_repository_advisory(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesCreateRepositoryAdvisoryPath>,
        _body: types::SecurityAdvisoriesCreateRepositoryAdvisory,
    ) -> types::SecurityAdvisoriesCreateRepositoryAdvisoryResponse {
        unimplemented!()
    }

    async fn security_advisories_create_private_vulnerability_report(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesCreatePrivateVulnerabilityReportPath>,
        _body: types::SecurityAdvisoriesCreatePrivateVulnerabilityReport,
    ) -> types::SecurityAdvisoriesCreatePrivateVulnerabilityReportResponse {
        unimplemented!()
    }

    async fn security_advisories_get_repository_advisory(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesGetRepositoryAdvisoryPath>,
    ) -> types::SecurityAdvisoriesGetRepositoryAdvisoryResponse {
        unimplemented!()
    }

    async fn security_advisories_update_repository_advisory(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesUpdateRepositoryAdvisoryPath>,
        _body: types::SecurityAdvisoriesUpdateRepositoryAdvisory,
    ) -> types::SecurityAdvisoriesUpdateRepositoryAdvisoryResponse {
        unimplemented!()
    }

    async fn security_advisories_list_repository_advisory_comments(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesListRepositoryAdvisoryCommentsPath>,
        _query: types::SecurityAdvisoriesListRepositoryAdvisoryCommentsQuery,
    ) -> types::SecurityAdvisoriesListRepositoryAdvisoryCommentsResponse {
        unimplemented!()
    }

    async fn security_advisories_create_repository_advisory_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesCreateRepositoryAdvisoryCommentPath>,
        _body: types::SecurityAdvisoriesCreateRepositoryAdvisoryComment,
    ) -> types::SecurityAdvisoriesCreateRepositoryAdvisoryCommentResponse {
        unimplemented!()
    }

    async fn security_advisories_get_repository_advisory_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesGetRepositoryAdvisoryCommentPath>,
    ) -> types::SecurityAdvisoriesGetRepositoryAdvisoryCommentResponse {
        unimplemented!()
    }

    async fn security_advisories_update_repository_advisory_comment(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesUpdateRepositoryAdvisoryCommentPath>,
        _body: types::SecurityAdvisoriesUpdateRepositoryAdvisoryComment,
    ) -> types::SecurityAdvisoriesUpdateRepositoryAdvisoryCommentResponse {
        unimplemented!()
    }

    async fn security_advisories_create_repository_advisory_cve_request(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesCreateRepositoryAdvisoryCveRequestPath>,
    ) -> types::SecurityAdvisoriesCreateRepositoryAdvisoryCveRequestResponse {
        unimplemented!()
    }

    async fn security_advisories_create_fork(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::SecurityAdvisoriesCreateForkPath>,
    ) -> types::SecurityAdvisoriesCreateForkResponse {
        unimplemented!()
    }

    async fn pull_request_stacks_list(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullRequestStacksListPath>,
        _query: types::PullRequestStacksListQuery,
    ) -> types::PullRequestStacksListResponse {
        unimplemented!()
    }

    async fn pull_request_stacks_create(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullRequestStacksCreatePath>,
        _body: types::PullRequestStacksCreate,
    ) -> types::PullRequestStacksCreateResponse {
        unimplemented!()
    }

    async fn pull_request_stacks_get(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullRequestStacksGetPath>,
    ) -> types::PullRequestStacksGetResponse {
        unimplemented!()
    }

    async fn pull_request_stacks_add(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullRequestStacksAddPath>,
        _body: types::PullRequestStacksAdd,
    ) -> types::PullRequestStacksAddResponse {
        unimplemented!()
    }

    async fn pull_request_stacks_unstack(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PullRequestStacksUnstackPath>,
    ) -> types::PullRequestStacksUnstackResponse {
        unimplemented!()
    }

    async fn activity_list_stargazers_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityListStargazersForRepoPath>,
        _query: types::ActivityListStargazersForRepoQuery,
    ) -> types::ActivityListStargazersForRepoResponse {
        unimplemented!()
    }

    async fn activity_get_stargazer_count_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityGetStargazerCountForRepoPath>,
    ) -> types::ActivityGetStargazerCountForRepoResponse {
        unimplemented!()
    }

    async fn activity_get_stargazer_history_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityGetStargazerHistoryForRepoPath>,
        _query: types::ActivityGetStargazerHistoryForRepoQuery,
    ) -> types::ActivityGetStargazerHistoryForRepoResponse {
        unimplemented!()
    }

    async fn repos_get_code_frequency_stats(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCodeFrequencyStatsPath>,
    ) -> types::ReposGetCodeFrequencyStatsResponse {
        unimplemented!()
    }

    async fn repos_get_commit_activity_stats(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetCommitActivityStatsPath>,
    ) -> types::ReposGetCommitActivityStatsResponse {
        unimplemented!()
    }

    async fn repos_get_contributors_stats(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetContributorsStatsPath>,
    ) -> types::ReposGetContributorsStatsResponse {
        unimplemented!()
    }

    async fn repos_get_participation_stats(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetParticipationStatsPath>,
    ) -> types::ReposGetParticipationStatsResponse {
        unimplemented!()
    }

    async fn repos_get_punch_card_stats(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetPunchCardStatsPath>,
    ) -> types::ReposGetPunchCardStatsResponse {
        unimplemented!()
    }

    async fn repos_create_commit_status(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateCommitStatusPath>,
        _body: types::ReposCreateCommitStatus,
    ) -> types::ReposCreateCommitStatusResponse {
        unimplemented!()
    }

    async fn activity_list_watchers_for_repo(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityListWatchersForRepoPath>,
        _query: types::ActivityListWatchersForRepoQuery,
    ) -> types::ActivityListWatchersForRepoResponse {
        unimplemented!()
    }

    async fn activity_delete_repo_subscription(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityDeleteRepoSubscriptionPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn activity_get_repo_subscription(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityGetRepoSubscriptionPath>,
    ) -> types::ActivityGetRepoSubscriptionResponse {
        unimplemented!()
    }

    async fn activity_set_repo_subscription(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivitySetRepoSubscriptionPath>,
        _body: types::ActivitySetRepoSubscription,
    ) -> Result<types::RepositorySubscription, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_tags(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListTagsPath>,
        _query: types::ReposListTagsQuery,
    ) -> types::ReposListTagsResponse {
        unimplemented!()
    }

    async fn repos_download_tarball_archive(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDownloadTarballArchivePath>,
    ) -> types::ReposDownloadTarballArchiveResponse {
        unimplemented!()
    }

    async fn repos_list_teams(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposListTeamsPath>,
        _query: types::ReposListTeamsQuery,
    ) -> types::ReposListTeamsResponse {
        unimplemented!()
    }

    async fn repos_get_all_topics(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetAllTopicsPath>,
        _query: types::ReposGetAllTopicsQuery,
    ) -> types::ReposGetAllTopicsResponse {
        unimplemented!()
    }

    async fn repos_replace_all_topics(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposReplaceAllTopicsPath>,
        _body: types::ReposReplaceAllTopics,
    ) -> types::ReposReplaceAllTopicsResponse {
        unimplemented!()
    }

    async fn repos_get_clones(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetClonesPath>,
        _query: types::ReposGetClonesQuery,
    ) -> types::ReposGetClonesResponse {
        unimplemented!()
    }

    async fn repos_get_top_paths(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetTopPathsPath>,
    ) -> types::ReposGetTopPathsResponse {
        unimplemented!()
    }

    async fn repos_get_top_referrers(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetTopReferrersPath>,
    ) -> types::ReposGetTopReferrersResponse {
        unimplemented!()
    }

    async fn repos_get_views(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposGetViewsPath>,
        _query: types::ReposGetViewsQuery,
    ) -> types::ReposGetViewsResponse {
        unimplemented!()
    }

    async fn repos_transfer(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposTransferPath>,
        _body: types::ReposTransfer,
    ) -> types::ReposTransferResponse {
        unimplemented!()
    }

    async fn repos_disable_vulnerability_alerts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDisableVulnerabilityAlertsPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_check_vulnerability_alerts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCheckVulnerabilityAlertsPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_enable_vulnerability_alerts(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposEnableVulnerabilityAlertsPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn repos_download_zipball_archive(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposDownloadZipballArchivePath>,
    ) -> types::ReposDownloadZipballArchiveResponse {
        unimplemented!()
    }

    async fn repos_create_using_template(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ReposCreateUsingTemplatePath>,
        _body: types::ReposCreateUsingTemplate,
    ) -> types::ReposCreateUsingTemplateResponse {
        unimplemented!()
    }

    async fn repos_list_public(
        _state: State<Self::State>,
        _query: types::ReposListPublicQuery,
    ) -> types::ReposListPublicResponse {
        unimplemented!()
    }

    async fn search_code(
        _state: State<Self::State>,
        _query: types::SearchCodeQuery,
    ) -> types::SearchCodeResponse {
        unimplemented!()
    }

    async fn search_commits(
        _state: State<Self::State>,
        _query: types::SearchCommitsQuery,
    ) -> types::SearchCommitsResponse {
        unimplemented!()
    }

    async fn search_issues_and_pull_requests(
        _state: State<Self::State>,
        _query: types::SearchIssuesAndPullRequestsQuery,
    ) -> types::SearchIssuesAndPullRequestsResponse {
        unimplemented!()
    }

    async fn search_labels(
        _state: State<Self::State>,
        _query: types::SearchLabelsQuery,
    ) -> types::SearchLabelsResponse {
        unimplemented!()
    }

    async fn search_repos(
        _state: State<Self::State>,
        _query: types::SearchReposQuery,
    ) -> types::SearchReposResponse {
        unimplemented!()
    }

    async fn search_topics(
        _state: State<Self::State>,
        _query: types::SearchTopicsQuery,
    ) -> types::SearchTopicsResponse {
        unimplemented!()
    }

    async fn search_users(
        _state: State<Self::State>,
        _query: types::SearchUsersQuery,
    ) -> types::SearchUsersResponse {
        unimplemented!()
    }

    async fn teams_delete_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
    ) -> types::TeamsDeleteLegacyResponse {
        unimplemented!()
    }

    async fn teams_get_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
    ) -> types::TeamsGetLegacyResponse {
        unimplemented!()
    }

    async fn teams_update_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
        _body: types::TeamsUpdateLegacy,
    ) -> types::TeamsUpdateLegacyResponse {
        unimplemented!()
    }

    async fn teams_list_pending_invitations_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
        _query: types::TeamsListPendingInvitationsLegacyQuery,
    ) -> types::TeamsListPendingInvitationsLegacyResponse {
        unimplemented!()
    }

    async fn teams_list_members_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
        _query: types::TeamsListMembersLegacyQuery,
    ) -> types::TeamsListMembersLegacyResponse {
        unimplemented!()
    }

    async fn teams_remove_member_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsRemoveMemberLegacyPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_get_member_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsGetMemberLegacyPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_add_member_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsAddMemberLegacyPath>,
    ) -> types::TeamsAddMemberLegacyResponse {
        unimplemented!()
    }

    async fn teams_remove_membership_for_user_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsRemoveMembershipForUserLegacyPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_get_membership_for_user_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsGetMembershipForUserLegacyPath>,
    ) -> types::TeamsGetMembershipForUserLegacyResponse {
        unimplemented!()
    }

    async fn teams_add_or_update_membership_for_user_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsAddOrUpdateMembershipForUserLegacyPath>,
        _body: types::TeamsAddOrUpdateMembershipForUserLegacy,
    ) -> types::TeamsAddOrUpdateMembershipForUserLegacyResponse {
        unimplemented!()
    }

    async fn teams_list_repos_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
        _query: types::TeamsListReposLegacyQuery,
    ) -> types::TeamsListReposLegacyResponse {
        unimplemented!()
    }

    async fn teams_remove_repo_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsRemoveRepoLegacyPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn teams_check_permissions_for_repo_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsCheckPermissionsForRepoLegacyPath>,
    ) -> types::TeamsCheckPermissionsForRepoLegacyResponse {
        unimplemented!()
    }

    async fn teams_add_or_update_repo_permissions_legacy(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::TeamsAddOrUpdateRepoPermissionsLegacyPath>,
        _body: types::TeamsAddOrUpdateRepoPermissionsLegacy,
    ) -> types::TeamsAddOrUpdateRepoPermissionsLegacyResponse {
        unimplemented!()
    }

    async fn teams_list_child_legacy(
        _state: State<Self::State>,
        _team_id: axum::extract::Path<i64>,
        _query: types::TeamsListChildLegacyQuery,
    ) -> types::TeamsListChildLegacyResponse {
        unimplemented!()
    }

    async fn users_get_authenticated(
        _state: State<Self::State>,
    ) -> types::UsersGetAuthenticatedResponse {
        unimplemented!()
    }

    async fn users_update_authenticated(
        _state: State<Self::State>,
        _body: types::UsersUpdateAuthenticated,
    ) -> types::UsersUpdateAuthenticatedResponse {
        unimplemented!()
    }

    async fn users_list_blocked_by_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListBlockedByAuthenticatedUserQuery,
    ) -> types::UsersListBlockedByAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_unblock(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersUnblockResponse {
        unimplemented!()
    }

    async fn users_check_blocked(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersCheckBlockedResponse {
        unimplemented!()
    }

    async fn users_block(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersBlockResponse {
        unimplemented!()
    }

    async fn codespaces_list_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::CodespacesListForAuthenticatedUserQuery,
    ) -> types::CodespacesListForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_create_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::CodespacesCreateForAuthenticatedUser,
    ) -> types::CodespacesCreateForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_list_secrets_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::CodespacesListSecretsForAuthenticatedUserQuery,
    ) -> types::CodespacesListSecretsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_get_public_key_for_authenticated_user(
        _state: State<Self::State>,
    ) -> Result<types::CodespacesUserPublicKey, StatusCode> {
        unimplemented!()
    }

    async fn codespaces_delete_secret_for_authenticated_user(
        _state: State<Self::State>,
        _secret_name: axum::extract::Path<String>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn codespaces_get_secret_for_authenticated_user(
        _state: State<Self::State>,
        _secret_name: axum::extract::Path<String>,
    ) -> Result<types::CodespacesSecret, StatusCode> {
        unimplemented!()
    }

    async fn codespaces_create_or_update_secret_for_authenticated_user(
        _state: State<Self::State>,
        _secret_name: axum::extract::Path<String>,
        _body: types::CodespacesCreateOrUpdateSecretForAuthenticatedUser,
    ) -> types::CodespacesCreateOrUpdateSecretForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_list_repositories_for_secret_for_authenticated_user(
        _state: State<Self::State>,
        _secret_name: axum::extract::Path<String>,
    ) -> types::CodespacesListRepositoriesForSecretForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_set_repositories_for_secret_for_authenticated_user(
        _state: State<Self::State>,
        _secret_name: axum::extract::Path<String>,
        _body: types::CodespacesSetRepositoriesForSecretForAuthenticatedUser,
    ) -> types::CodespacesSetRepositoriesForSecretForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_remove_repository_for_secret_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::CodespacesRemoveRepositoryForSecretForAuthenticatedUserPath,
        >,
    ) -> types::CodespacesRemoveRepositoryForSecretForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_add_repository_for_secret_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesAddRepositoryForSecretForAuthenticatedUserPath>,
    ) -> types::CodespacesAddRepositoryForSecretForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_delete_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
    ) -> types::CodespacesDeleteForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_get_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
    ) -> types::CodespacesGetForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_update_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
        _body: types::CodespacesUpdateForAuthenticatedUser,
    ) -> types::CodespacesUpdateForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_export_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
    ) -> types::CodespacesExportForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_get_export_details_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CodespacesGetExportDetailsForAuthenticatedUserPath>,
    ) -> types::CodespacesGetExportDetailsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_codespace_machines_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
    ) -> types::CodespacesCodespaceMachinesForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_publish_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
        _body: types::CodespacesPublishForAuthenticatedUser,
    ) -> types::CodespacesPublishForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_start_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
    ) -> types::CodespacesStartForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn codespaces_stop_for_authenticated_user(
        _state: State<Self::State>,
        _codespace_name: axum::extract::Path<String>,
    ) -> types::CodespacesStopForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn packages_list_docker_migration_conflicting_packages_for_authenticated_user(
        _state: State<Self::State>,
    ) -> Result<
        types::PackagesListDockerMigrationConflictingPackagesForAuthenticatedUserBody,
        StatusCode,
    > {
        unimplemented!()
    }

    async fn users_set_primary_email_visibility_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersSetPrimaryEmailVisibilityForAuthenticatedUser,
    ) -> types::UsersSetPrimaryEmailVisibilityForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_email_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersDeleteEmailForAuthenticatedUser,
    ) -> types::UsersDeleteEmailForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_emails_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListEmailsForAuthenticatedUserQuery,
    ) -> types::UsersListEmailsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_add_email_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersAddEmailForAuthenticatedUser,
    ) -> types::UsersAddEmailForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_followers_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListFollowersForAuthenticatedUserQuery,
    ) -> types::UsersListFollowersForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_followed_by_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListFollowedByAuthenticatedUserQuery,
    ) -> types::UsersListFollowedByAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_unfollow(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersUnfollowResponse {
        unimplemented!()
    }

    async fn users_check_person_is_followed_by_authenticated(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersCheckPersonIsFollowedByAuthenticatedResponse {
        unimplemented!()
    }

    async fn users_follow(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersFollowResponse {
        unimplemented!()
    }

    async fn users_list_gpg_keys_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListGpgKeysForAuthenticatedUserQuery,
    ) -> types::UsersListGpgKeysForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_create_gpg_key_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersCreateGpgKeyForAuthenticatedUser,
    ) -> types::UsersCreateGpgKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_gpg_key_for_authenticated_user(
        _state: State<Self::State>,
        _gpg_key_id: axum::extract::Path<i64>,
    ) -> types::UsersDeleteGpgKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_get_gpg_key_for_authenticated_user(
        _state: State<Self::State>,
        _gpg_key_id: axum::extract::Path<i64>,
    ) -> types::UsersGetGpgKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn apps_list_installations_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::AppsListInstallationsForAuthenticatedUserQuery,
    ) -> types::AppsListInstallationsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn apps_list_installation_repos_for_authenticated_user(
        _state: State<Self::State>,
        _installation_id: axum::extract::Path<i64>,
        _query: types::AppsListInstallationReposForAuthenticatedUserQuery,
    ) -> types::AppsListInstallationReposForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn apps_remove_repo_from_installation_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AppsRemoveRepoFromInstallationForAuthenticatedUserPath>,
    ) -> types::AppsRemoveRepoFromInstallationForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn apps_add_repo_to_installation_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::AppsAddRepoToInstallationForAuthenticatedUserPath>,
    ) -> types::AppsAddRepoToInstallationForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn interactions_remove_restrictions_for_authenticated_user(
        _state: State<Self::State>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn interactions_get_restrictions_for_authenticated_user(
        _state: State<Self::State>,
    ) -> types::InteractionsGetRestrictionsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn interactions_set_restrictions_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::InteractionsSetRestrictionsForAuthenticatedUser,
    ) -> types::InteractionsSetRestrictionsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_issue_fields_for_authenticated_user(
        _state: State<Self::State>,
    ) -> types::UsersListIssueFieldsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_create_issue_field_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersCreateIssueFieldForAuthenticatedUser,
    ) -> types::UsersCreateIssueFieldForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_issue_field_for_authenticated_user(
        _state: State<Self::State>,
        _issue_field_id: axum::extract::Path<i64>,
    ) -> types::UsersDeleteIssueFieldForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_update_issue_field_for_authenticated_user(
        _state: State<Self::State>,
        _issue_field_id: axum::extract::Path<i64>,
        _body: types::UsersUpdateIssueFieldForAuthenticatedUser,
    ) -> types::UsersUpdateIssueFieldForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_issue_types_for_authenticated_user(
        _state: State<Self::State>,
    ) -> types::UsersListIssueTypesForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_create_issue_type_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersCreateIssueTypeForAuthenticatedUser,
    ) -> types::UsersCreateIssueTypeForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_issue_type_for_authenticated_user(
        _state: State<Self::State>,
        _issue_type_id: axum::extract::Path<i64>,
    ) -> types::UsersDeleteIssueTypeForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_update_issue_type_for_authenticated_user(
        _state: State<Self::State>,
        _issue_type_id: axum::extract::Path<i64>,
        _body: types::UsersUpdateIssueTypeForAuthenticatedUser,
    ) -> types::UsersUpdateIssueTypeForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn issues_list_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::IssuesListForAuthenticatedUserQuery,
    ) -> types::IssuesListForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_public_ssh_keys_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListPublicSshKeysForAuthenticatedUserQuery,
    ) -> types::UsersListPublicSshKeysForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_create_public_ssh_key_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersCreatePublicSshKeyForAuthenticatedUser,
    ) -> types::UsersCreatePublicSshKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_public_ssh_key_for_authenticated_user(
        _state: State<Self::State>,
        _key_id: axum::extract::Path<i64>,
    ) -> types::UsersDeletePublicSshKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_get_public_ssh_key_for_authenticated_user(
        _state: State<Self::State>,
        _key_id: axum::extract::Path<i64>,
    ) -> types::UsersGetPublicSshKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn apps_list_subscriptions_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::AppsListSubscriptionsForAuthenticatedUserQuery,
    ) -> types::AppsListSubscriptionsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn apps_list_subscriptions_for_authenticated_user_stubbed(
        _state: State<Self::State>,
        _query: types::AppsListSubscriptionsForAuthenticatedUserStubbedQuery,
    ) -> types::AppsListSubscriptionsForAuthenticatedUserStubbedResponse {
        unimplemented!()
    }

    async fn orgs_list_memberships_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::OrgsListMembershipsForAuthenticatedUserQuery,
    ) -> types::OrgsListMembershipsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn orgs_get_membership_for_authenticated_user(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
    ) -> types::OrgsGetMembershipForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn orgs_update_membership_for_authenticated_user(
        _state: State<Self::State>,
        _org: axum::extract::Path<String>,
        _body: types::OrgsUpdateMembershipForAuthenticatedUser,
    ) -> types::OrgsUpdateMembershipForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_list_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::MigrationsListForAuthenticatedUserQuery,
    ) -> types::MigrationsListForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_start_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::MigrationsStartForAuthenticatedUser,
    ) -> types::MigrationsStartForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_get_status_for_authenticated_user(
        _state: State<Self::State>,
        _migration_id: axum::extract::Path<i64>,
        _query: types::MigrationsGetStatusForAuthenticatedUserQuery,
    ) -> types::MigrationsGetStatusForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_delete_archive_for_authenticated_user(
        _state: State<Self::State>,
        _migration_id: axum::extract::Path<i64>,
    ) -> types::MigrationsDeleteArchiveForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_get_archive_for_authenticated_user(
        _state: State<Self::State>,
        _migration_id: axum::extract::Path<i64>,
    ) -> types::MigrationsGetArchiveForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_unlock_repo_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::MigrationsUnlockRepoForAuthenticatedUserPath>,
    ) -> types::MigrationsUnlockRepoForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn migrations_list_repos_for_authenticated_user(
        _state: State<Self::State>,
        _migration_id: axum::extract::Path<i64>,
        _query: types::MigrationsListReposForAuthenticatedUserQuery,
    ) -> types::MigrationsListReposForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn orgs_list_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::OrgsListForAuthenticatedUserQuery,
    ) -> types::OrgsListForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn packages_list_packages_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::PackagesListPackagesForAuthenticatedUserQuery,
    ) -> Result<types::PackagesListPackagesForAuthenticatedUserBody, StatusCode> {
        unimplemented!()
    }

    async fn packages_delete_package_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesDeletePackageForAuthenticatedUserPath>,
    ) -> types::PackagesDeletePackageForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn packages_get_package_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetPackageForAuthenticatedUserPath>,
    ) -> Result<types::Package, StatusCode> {
        unimplemented!()
    }

    async fn packages_restore_package_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesRestorePackageForAuthenticatedUserPath>,
        _query: types::PackagesRestorePackageForAuthenticatedUserQuery,
    ) -> types::PackagesRestorePackageForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn packages_get_all_package_versions_for_package_owned_by_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<
            types::PackagesGetAllPackageVersionsForPackageOwnedByAuthenticatedUserPath,
        >,
        _query: types::PackagesGetAllPackageVersionsForPackageOwnedByAuthenticatedUserQuery,
    ) -> types::PackagesGetAllPackageVersionsForPackageOwnedByAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn packages_delete_package_version_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesDeletePackageVersionForAuthenticatedUserPath>,
    ) -> types::PackagesDeletePackageVersionForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn packages_get_package_version_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetPackageVersionForAuthenticatedUserPath>,
    ) -> Result<types::PackageVersion, StatusCode> {
        unimplemented!()
    }

    async fn packages_restore_package_version_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesRestorePackageVersionForAuthenticatedUserPath>,
    ) -> types::PackagesRestorePackageVersionForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_public_emails_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListPublicEmailsForAuthenticatedUserQuery,
    ) -> types::UsersListPublicEmailsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn repos_list_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::ReposListForAuthenticatedUserQuery,
    ) -> types::ReposListForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn repos_create_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::ReposCreateForAuthenticatedUser,
    ) -> types::ReposCreateForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn repos_list_invitations_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::ReposListInvitationsForAuthenticatedUserQuery,
    ) -> types::ReposListInvitationsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn repos_decline_invitation_for_authenticated_user(
        _state: State<Self::State>,
        _invitation_id: axum::extract::Path<i64>,
    ) -> types::ReposDeclineInvitationForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn repos_accept_invitation_for_authenticated_user(
        _state: State<Self::State>,
        _invitation_id: axum::extract::Path<i64>,
    ) -> types::ReposAcceptInvitationForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_social_account_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersDeleteSocialAccountForAuthenticatedUser,
    ) -> types::UsersDeleteSocialAccountForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_social_accounts_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListSocialAccountsForAuthenticatedUserQuery,
    ) -> types::UsersListSocialAccountsForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_add_social_account_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersAddSocialAccountForAuthenticatedUser,
    ) -> types::UsersAddSocialAccountForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list_ssh_signing_keys_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::UsersListSshSigningKeysForAuthenticatedUserQuery,
    ) -> types::UsersListSshSigningKeysForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_create_ssh_signing_key_for_authenticated_user(
        _state: State<Self::State>,
        _body: types::UsersCreateSshSigningKeyForAuthenticatedUser,
    ) -> types::UsersCreateSshSigningKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_delete_ssh_signing_key_for_authenticated_user(
        _state: State<Self::State>,
        _ssh_signing_key_id: axum::extract::Path<i64>,
    ) -> types::UsersDeleteSshSigningKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_get_ssh_signing_key_for_authenticated_user(
        _state: State<Self::State>,
        _ssh_signing_key_id: axum::extract::Path<i64>,
    ) -> types::UsersGetSshSigningKeyForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_list_repos_starred_by_authenticated_user(
        _state: State<Self::State>,
        _query: types::ActivityListReposStarredByAuthenticatedUserQuery,
        _accept: types::Accept,
    ) -> types::ActivityListReposStarredByAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_unstar_repo_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityUnstarRepoForAuthenticatedUserPath>,
    ) -> types::ActivityUnstarRepoForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_check_repo_is_starred_by_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityCheckRepoIsStarredByAuthenticatedUserPath>,
    ) -> types::ActivityCheckRepoIsStarredByAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_star_repo_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityStarRepoForAuthenticatedUserPath>,
    ) -> types::ActivityStarRepoForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn activity_list_watched_repos_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::ActivityListWatchedReposForAuthenticatedUserQuery,
    ) -> types::ActivityListWatchedReposForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn teams_list_for_authenticated_user(
        _state: State<Self::State>,
        _query: types::TeamsListForAuthenticatedUserQuery,
    ) -> types::TeamsListForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_get_by_id(
        _state: State<Self::State>,
        _account_id: axum::extract::Path<i64>,
    ) -> types::UsersGetByIdResponse {
        unimplemented!()
    }

    async fn projects_create_draft_item_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsCreateDraftItemForAuthenticatedUserPath>,
        _body: types::ProjectsCreateDraftItemForAuthenticatedUser,
    ) -> types::ProjectsCreateDraftItemForAuthenticatedUserResponse {
        unimplemented!()
    }

    async fn users_list(
        _state: State<Self::State>,
        _query: types::UsersListQuery,
    ) -> types::UsersListResponse {
        unimplemented!()
    }

    async fn projects_create_view_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsCreateViewForUserPath>,
        _body: types::ProjectsCreateViewForUser,
    ) -> types::ProjectsCreateViewForUserResponse {
        unimplemented!()
    }

    async fn users_get_by_username(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::UsersGetByUsernameResponse {
        unimplemented!()
    }

    async fn users_list_attestations_bulk(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListAttestationsBulkQuery,
        _body: types::UsersListAttestationsBulk,
    ) -> Result<types::UsersListAttestationsBulkStatus200JsonBody, StatusCode> {
        unimplemented!()
    }

    async fn users_delete_attestations_bulk(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _body: types::UsersDeleteAttestationsBulk,
    ) -> types::UsersDeleteAttestationsBulkResponse {
        unimplemented!()
    }

    async fn users_delete_attestations_by_subject_digest(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::UsersDeleteAttestationsBySubjectDigestPath>,
    ) -> types::UsersDeleteAttestationsBySubjectDigestResponse {
        unimplemented!()
    }

    async fn users_delete_attestations_by_id(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::UsersDeleteAttestationsByIdPath>,
    ) -> types::UsersDeleteAttestationsByIdResponse {
        unimplemented!()
    }

    async fn users_list_attestations(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::UsersListAttestationsPath>,
        _query: types::UsersListAttestationsQuery,
    ) -> types::UsersListAttestationsResponse {
        unimplemented!()
    }

    async fn copilot_spaces_list_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::CopilotSpacesListForUserQuery,
    ) -> types::CopilotSpacesListForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_create_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _body: types::CopilotSpacesCreateForUser,
    ) -> types::CopilotSpacesCreateForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_delete_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesDeleteForUserPath>,
    ) -> types::CopilotSpacesDeleteForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_get_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesGetForUserPath>,
    ) -> types::CopilotSpacesGetForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_update_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesUpdateForUserPath>,
        _body: types::CopilotSpacesUpdateForUser,
    ) -> types::CopilotSpacesUpdateForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_list_collaborators_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesListCollaboratorsForUserPath>,
    ) -> types::CopilotSpacesListCollaboratorsForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_add_collaborator_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesAddCollaboratorForUserPath>,
        _body: types::CopilotSpacesAddCollaboratorForUser,
    ) -> types::CopilotSpacesAddCollaboratorForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_remove_collaborator_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesRemoveCollaboratorForUserPath>,
    ) -> types::CopilotSpacesRemoveCollaboratorForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_update_collaborator_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesUpdateCollaboratorForUserPath>,
        _body: types::CopilotSpacesUpdateCollaboratorForUser,
    ) -> types::CopilotSpacesUpdateCollaboratorForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_list_resources_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesListResourcesForUserPath>,
    ) -> types::CopilotSpacesListResourcesForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_create_resource_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesCreateResourceForUserPath>,
        _body: types::CopilotSpacesCreateResourceForUser,
    ) -> types::CopilotSpacesCreateResourceForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_delete_resource_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesDeleteResourceForUserPath>,
    ) -> types::CopilotSpacesDeleteResourceForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_get_resource_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesGetResourceForUserPath>,
    ) -> types::CopilotSpacesGetResourceForUserResponse {
        unimplemented!()
    }

    async fn copilot_spaces_update_resource_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::CopilotSpacesUpdateResourceForUserPath>,
        _body: types::CopilotSpacesUpdateResourceForUser,
    ) -> types::CopilotSpacesUpdateResourceForUserResponse {
        unimplemented!()
    }

    async fn packages_list_docker_migration_conflicting_packages_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> types::PackagesListDockerMigrationConflictingPackagesForUserResponse {
        unimplemented!()
    }

    async fn activity_list_events_for_authenticated_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ActivityListEventsForAuthenticatedUserQuery,
    ) -> Result<types::ActivityListEventsForAuthenticatedUserBody, StatusCode> {
        unimplemented!()
    }

    async fn activity_list_org_events_for_authenticated_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ActivityListOrgEventsForAuthenticatedUserPath>,
        _query: types::ActivityListOrgEventsForAuthenticatedUserQuery,
    ) -> Result<types::ActivityListOrgEventsForAuthenticatedUserBody, StatusCode> {
        unimplemented!()
    }

    async fn activity_list_public_events_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ActivityListPublicEventsForUserQuery,
    ) -> Result<types::ActivityListPublicEventsForUserBody, StatusCode> {
        unimplemented!()
    }

    async fn users_list_followers_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListFollowersForUserQuery,
    ) -> types::UsersListFollowersForUserResponse {
        unimplemented!()
    }

    async fn users_list_following_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListFollowingForUserQuery,
    ) -> types::UsersListFollowingForUserResponse {
        unimplemented!()
    }

    async fn users_check_following_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::UsersCheckFollowingForUserPath>,
    ) -> Result<(), StatusCode> {
        unimplemented!()
    }

    async fn gists_list_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::GistsListForUserQuery,
    ) -> types::GistsListForUserResponse {
        unimplemented!()
    }

    async fn users_list_gpg_keys_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListGpgKeysForUserQuery,
    ) -> types::UsersListGpgKeysForUserResponse {
        unimplemented!()
    }

    async fn users_get_context_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersGetContextForUserQuery,
    ) -> types::UsersGetContextForUserResponse {
        unimplemented!()
    }

    async fn apps_get_user_installation(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
    ) -> Result<types::Installation, StatusCode> {
        unimplemented!()
    }

    async fn users_list_public_keys_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListPublicKeysForUserQuery,
    ) -> types::UsersListPublicKeysForUserResponse {
        unimplemented!()
    }

    async fn orgs_list_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::OrgsListForUserQuery,
    ) -> types::OrgsListForUserResponse {
        unimplemented!()
    }

    async fn packages_list_packages_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::PackagesListPackagesForUserQuery,
    ) -> types::PackagesListPackagesForUserResponse {
        unimplemented!()
    }

    async fn packages_delete_package_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesDeletePackageForUserPath>,
    ) -> types::PackagesDeletePackageForUserResponse {
        unimplemented!()
    }

    async fn packages_get_package_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetPackageForUserPath>,
    ) -> Result<types::Package, StatusCode> {
        unimplemented!()
    }

    async fn packages_restore_package_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesRestorePackageForUserPath>,
        _query: types::PackagesRestorePackageForUserQuery,
    ) -> types::PackagesRestorePackageForUserResponse {
        unimplemented!()
    }

    async fn packages_get_all_package_versions_for_package_owned_by_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetAllPackageVersionsForPackageOwnedByUserPath>,
    ) -> types::PackagesGetAllPackageVersionsForPackageOwnedByUserResponse {
        unimplemented!()
    }

    async fn packages_delete_package_version_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesDeletePackageVersionForUserPath>,
    ) -> types::PackagesDeletePackageVersionForUserResponse {
        unimplemented!()
    }

    async fn packages_get_package_version_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesGetPackageVersionForUserPath>,
    ) -> Result<types::PackageVersion, StatusCode> {
        unimplemented!()
    }

    async fn packages_restore_package_version_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::PackagesRestorePackageVersionForUserPath>,
    ) -> types::PackagesRestorePackageVersionForUserResponse {
        unimplemented!()
    }

    async fn projects_list_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ProjectsListForUserQuery,
    ) -> types::ProjectsListForUserResponse {
        unimplemented!()
    }

    async fn projects_get_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsGetForUserPath>,
    ) -> types::ProjectsGetForUserResponse {
        unimplemented!()
    }

    async fn projects_list_fields_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsListFieldsForUserPath>,
        _query: types::ProjectsListFieldsForUserQuery,
    ) -> types::ProjectsListFieldsForUserResponse {
        unimplemented!()
    }

    async fn projects_add_field_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsAddFieldForUserPath>,
        _body: types::ProjectsAddFieldForUser,
    ) -> types::ProjectsAddFieldForUserResponse {
        unimplemented!()
    }

    async fn projects_get_field_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsGetFieldForUserPath>,
    ) -> types::ProjectsGetFieldForUserResponse {
        unimplemented!()
    }

    async fn projects_list_items_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsListItemsForUserPath>,
        _query: types::ProjectsListItemsForUserQuery,
    ) -> types::ProjectsListItemsForUserResponse {
        unimplemented!()
    }

    async fn projects_add_item_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsAddItemForUserPath>,
        _body: types::ProjectsAddItemForUser,
    ) -> types::ProjectsAddItemForUserResponse {
        unimplemented!()
    }

    async fn projects_delete_item_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsDeleteItemForUserPath>,
    ) -> types::ProjectsDeleteItemForUserResponse {
        unimplemented!()
    }

    async fn projects_get_user_item(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsGetUserItemPath>,
        _query: types::ProjectsGetUserItemQuery,
    ) -> types::ProjectsGetUserItemResponse {
        unimplemented!()
    }

    async fn projects_update_item_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsUpdateItemForUserPath>,
        _body: types::ProjectsUpdateItemForUser,
    ) -> types::ProjectsUpdateItemForUserResponse {
        unimplemented!()
    }

    async fn projects_list_view_items_for_user(
        _state: State<Self::State>,
        _path: axum::extract::Path<types::ProjectsListViewItemsForUserPath>,
        _query: types::ProjectsListViewItemsForUserQuery,
    ) -> types::ProjectsListViewItemsForUserResponse {
        unimplemented!()
    }

    async fn activity_list_received_events_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ActivityListReceivedEventsForUserQuery,
    ) -> Result<types::ActivityListReceivedEventsForUserBody, StatusCode> {
        unimplemented!()
    }

    async fn activity_list_received_public_events_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ActivityListReceivedPublicEventsForUserQuery,
    ) -> Result<types::ActivityListReceivedPublicEventsForUserBody, StatusCode> {
        unimplemented!()
    }

    async fn repos_list_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ReposListForUserQuery,
    ) -> types::ReposListForUserResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_ai_credit_usage_report_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingAiCreditUsageReportUserQuery,
    ) -> types::BillingGetGithubBillingAiCreditUsageReportUserResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_premium_request_usage_report_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingPremiumRequestUsageReportUserQuery,
    ) -> types::BillingGetGithubBillingPremiumRequestUsageReportUserResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_usage_report_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingUsageReportUserQuery,
    ) -> types::BillingGetGithubBillingUsageReportUserResponse {
        unimplemented!()
    }

    async fn billing_get_github_billing_usage_summary_report_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::BillingGetGithubBillingUsageSummaryReportUserQuery,
    ) -> types::BillingGetGithubBillingUsageSummaryReportUserResponse {
        unimplemented!()
    }

    async fn users_list_social_accounts_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListSocialAccountsForUserQuery,
    ) -> types::UsersListSocialAccountsForUserResponse {
        unimplemented!()
    }

    async fn users_list_ssh_signing_keys_for_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::UsersListSshSigningKeysForUserQuery,
    ) -> types::UsersListSshSigningKeysForUserResponse {
        unimplemented!()
    }

    async fn activity_list_repos_starred_by_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ActivityListReposStarredByUserQuery,
    ) -> types::ActivityListReposStarredByUserResponse {
        unimplemented!()
    }

    async fn activity_list_repos_watched_by_user(
        _state: State<Self::State>,
        _username: axum::extract::Path<String>,
        _query: types::ActivityListReposWatchedByUserQuery,
    ) -> types::ActivityListReposWatchedByUserResponse {
        unimplemented!()
    }

    async fn meta_get_all_versions(
        _state: State<Self::State>,
    ) -> types::MetaGetAllVersionsResponse {
        unimplemented!()
    }

    /// Return a sample Zen message to exercise the generated router.
    async fn meta_get_zen(_state: State<Self::State>) -> types::MetaGetZenResponse {
        types::MetaGetZenResponse::Status200TextPlain {
            body: "Keep it simple.".to_owned(),
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3003").await?;
    println!(
        "GitHub example listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, git_hub_api::router::<Stub>().with_state(())).await
}
