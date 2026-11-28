//! Runs the full OpenAI route table with a sample response for `GET /models`.

pub mod open_ai_api;

use axum::{extract::State, http::StatusCode};
use open_ai_api::{OpenAIApi, types};

const DEMO_TOKEN: &str = "openai-example";

/// Supplies the sample model list and stubs for the remaining operations.
struct Stub;

impl OpenAIApi for Stub {
    type State = ();

    type AuthContext = ();

    async fn list_assistants(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAssistantsQuery,
    ) -> types::ListAssistantsHttpResponse {
        unimplemented!()
    }

    async fn create_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAssistant,
    ) -> types::CreateAssistantResponse {
        unimplemented!()
    }

    async fn delete_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _assistant_id: axum::extract::Path<String>,
    ) -> types::DeleteAssistantHttpResponse {
        unimplemented!()
    }

    async fn get_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _assistant_id: axum::extract::Path<String>,
    ) -> types::GetAssistantResponse {
        unimplemented!()
    }

    async fn modify_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _assistant_id: axum::extract::Path<String>,
        _body: types::ModifyAssistant,
    ) -> types::ModifyAssistantResponse {
        unimplemented!()
    }

    async fn create_speech(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateSpeech,
    ) -> types::CreateSpeechResponse {
        unimplemented!()
    }

    async fn create_transcription(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateTranscription,
    ) -> types::CreateTranscriptionResponse {
        unimplemented!()
    }

    async fn create_translation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateTranslation,
    ) -> types::CreateTranslationResponse {
        unimplemented!()
    }

    async fn list_voice_consents(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVoiceConsentsQuery,
    ) -> types::ListVoiceConsentsResponse {
        unimplemented!()
    }

    async fn create_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVoiceConsent,
    ) -> types::CreateVoiceConsentResponse {
        unimplemented!()
    }

    async fn delete_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _consent_id: axum::extract::Path<String>,
    ) -> types::DeleteVoiceConsentResponse {
        unimplemented!()
    }

    async fn get_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _consent_id: axum::extract::Path<String>,
    ) -> types::GetVoiceConsentResponse {
        unimplemented!()
    }

    async fn update_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _consent_id: axum::extract::Path<String>,
        _body: types::UpdateVoiceConsent,
    ) -> types::UpdateVoiceConsentResponse {
        unimplemented!()
    }

    async fn create_voice_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVoiceMultipart,
    ) -> types::CreateVoiceMultipartResponse {
        unimplemented!()
    }

    async fn create_voice_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVoiceJson,
    ) -> types::CreateVoiceJsonResponse {
        unimplemented!()
    }

    async fn delete_voice(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _voice_id: axum::extract::Path<String>,
    ) -> types::DeleteVoiceResponse {
        unimplemented!()
    }

    async fn list_batches(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListBatchesQuery,
    ) -> types::ListBatchesHttpResponse {
        unimplemented!()
    }

    async fn create_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateBatch,
    ) -> types::CreateBatchResponse {
        unimplemented!()
    }

    async fn retrieve_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _batch_id: axum::extract::Path<String>,
    ) -> types::RetrieveBatchResponse {
        unimplemented!()
    }

    async fn cancel_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _batch_id: axum::extract::Path<String>,
    ) -> types::CancelBatchResponse {
        unimplemented!()
    }

    async fn list_chat_completions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListChatCompletionsQuery,
    ) -> types::ListChatCompletionsResponse {
        unimplemented!()
    }

    async fn create_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateChatCompletion,
    ) -> types::CreateChatCompletionHttpResponse {
        unimplemented!()
    }

    async fn delete_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
    ) -> types::DeleteChatCompletionResponse {
        unimplemented!()
    }

    async fn get_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
    ) -> types::GetChatCompletionResponse {
        unimplemented!()
    }

    async fn update_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
        _body: types::UpdateChatCompletion,
    ) -> types::UpdateChatCompletionResponse {
        unimplemented!()
    }

    async fn get_chat_completion_messages(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
        _query: types::GetChatCompletionMessagesQuery,
    ) -> types::GetChatCompletionMessagesResponse {
        unimplemented!()
    }

    async fn create_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateCompletion,
    ) -> types::CreateCompletionHttpResponse {
        unimplemented!()
    }

    async fn list_containers(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListContainersQuery,
    ) -> types::ListContainersResponse {
        unimplemented!()
    }

    async fn create_container(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateContainer,
    ) -> types::CreateContainerResponse {
        unimplemented!()
    }

    async fn delete_container(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
    ) -> types::DeleteContainerResponse {
        unimplemented!()
    }

    async fn retrieve_container(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
    ) -> types::RetrieveContainerResponse {
        unimplemented!()
    }

    async fn list_container_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
        _query: types::ListContainerFilesQuery,
    ) -> types::ListContainerFilesResponse {
        unimplemented!()
    }

    async fn create_container_file_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
        _body: types::CreateContainerFileMultipart,
    ) -> types::CreateContainerFileMultipartResponse {
        unimplemented!()
    }

    async fn create_container_file_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
        _body: types::CreateContainerFileJson,
    ) -> types::CreateContainerFileJsonResponse {
        unimplemented!()
    }

    async fn delete_container_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteContainerFilePath>,
    ) -> types::DeleteContainerFileResponse {
        unimplemented!()
    }

    async fn retrieve_container_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveContainerFilePath>,
    ) -> types::RetrieveContainerFileResponse {
        unimplemented!()
    }

    async fn retrieve_container_file_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveContainerFileContentPath>,
        _accept: types::Accept,
    ) -> types::RetrieveContainerFileContentResponse {
        unimplemented!()
    }

    async fn list_conversation_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
        _query: types::ListConversationItemsQuery,
    ) -> types::ListConversationItemsResponse {
        unimplemented!()
    }

    async fn create_conversation_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
        _query: types::CreateConversationItemsQuery,
        _body: types::CreateConversationItems,
    ) -> types::CreateConversationItemsResponse {
        unimplemented!()
    }

    async fn delete_conversation_item(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteConversationItemPath>,
    ) -> types::DeleteConversationItemResponse {
        unimplemented!()
    }

    async fn get_conversation_item(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetConversationItemPath>,
        _query: types::GetConversationItemQuery,
    ) -> types::GetConversationItemResponse {
        unimplemented!()
    }

    async fn create_embedding(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateEmbedding,
    ) -> types::CreateEmbeddingHttpResponse {
        unimplemented!()
    }

    async fn list_evals(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListEvalsQuery,
    ) -> types::ListEvalsResponse {
        unimplemented!()
    }

    async fn create_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateEval,
    ) -> types::CreateEvalResponse {
        unimplemented!()
    }

    async fn delete_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
    ) -> types::DeleteEvalResponse {
        unimplemented!()
    }

    async fn get_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
    ) -> types::GetEvalResponse {
        unimplemented!()
    }

    async fn update_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
        _body: types::UpdateEval,
    ) -> types::UpdateEvalResponse {
        unimplemented!()
    }

    async fn get_eval_runs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
        _query: types::GetEvalRunsQuery,
    ) -> types::GetEvalRunsResponse {
        unimplemented!()
    }

    async fn create_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
        _body: types::CreateEvalRun,
    ) -> types::CreateEvalRunResponse {
        unimplemented!()
    }

    async fn delete_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteEvalRunPath>,
    ) -> types::DeleteEvalRunResponse {
        unimplemented!()
    }

    async fn get_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetEvalRunPath>,
    ) -> types::GetEvalRunResponse {
        unimplemented!()
    }

    async fn cancel_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CancelEvalRunPath>,
    ) -> types::CancelEvalRunResponse {
        unimplemented!()
    }

    async fn get_eval_run_output_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetEvalRunOutputItemsPath>,
        _query: types::GetEvalRunOutputItemsQuery,
    ) -> types::GetEvalRunOutputItemsResponse {
        unimplemented!()
    }

    async fn get_eval_run_output_item(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetEvalRunOutputItemPath>,
    ) -> types::GetEvalRunOutputItemResponse {
        unimplemented!()
    }

    async fn list_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListFilesQuery,
    ) -> types::ListFilesHttpResponse {
        unimplemented!()
    }

    async fn create_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateFile,
    ) -> types::CreateFileResponse {
        unimplemented!()
    }

    async fn delete_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _file_id: axum::extract::Path<String>,
    ) -> types::DeleteFileHttpResponse {
        unimplemented!()
    }

    async fn retrieve_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _file_id: axum::extract::Path<String>,
    ) -> types::RetrieveFileResponse {
        unimplemented!()
    }

    async fn download_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _file_id: axum::extract::Path<String>,
        _accept: types::Accept,
    ) -> types::DownloadFileResponse {
        unimplemented!()
    }

    async fn run_grader(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::RunGrader,
    ) -> types::RunGraderHttpResponse {
        unimplemented!()
    }

    async fn validate_grader(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::ValidateGrader,
    ) -> types::ValidateGraderHttpResponse {
        unimplemented!()
    }

    async fn list_fine_tuning_checkpoint_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuned_model_checkpoint: axum::extract::Path<String>,
        _query: types::ListFineTuningCheckpointPermissionsQuery,
    ) -> types::ListFineTuningCheckpointPermissionsResponse {
        unimplemented!()
    }

    async fn create_fine_tuning_checkpoint_permission(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuned_model_checkpoint: axum::extract::Path<String>,
        _body: types::CreateFineTuningCheckpointPermission,
    ) -> types::CreateFineTuningCheckpointPermissionResponse {
        unimplemented!()
    }

    async fn delete_fine_tuning_checkpoint_permission(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteFineTuningCheckpointPermissionPath>,
    ) -> types::DeleteFineTuningCheckpointPermissionHttpResponse {
        unimplemented!()
    }

    async fn list_paginated_fine_tuning_jobs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListPaginatedFineTuningJobsQuery,
    ) -> types::ListPaginatedFineTuningJobsHttpResponse {
        unimplemented!()
    }

    async fn create_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateFineTuningJob,
    ) -> types::CreateFineTuningJobResponse {
        unimplemented!()
    }

    async fn retrieve_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::RetrieveFineTuningJobResponse {
        unimplemented!()
    }

    async fn cancel_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::CancelFineTuningJobResponse {
        unimplemented!()
    }

    async fn list_fine_tuning_job_checkpoints(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
        _query: types::ListFineTuningJobCheckpointsQuery,
    ) -> types::ListFineTuningJobCheckpointsHttpResponse {
        unimplemented!()
    }

    async fn list_fine_tuning_events(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
        _query: types::ListFineTuningEventsQuery,
    ) -> types::ListFineTuningEventsResponse {
        unimplemented!()
    }

    async fn pause_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::PauseFineTuningJobResponse {
        unimplemented!()
    }

    async fn resume_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::ResumeFineTuningJobResponse {
        unimplemented!()
    }

    async fn create_image_edit_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateImageEditMultipart,
    ) -> types::CreateImageEditMultipartResponse {
        unimplemented!()
    }

    async fn create_image_edit_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateImageEditJson,
    ) -> types::CreateImageEditJsonResponse {
        unimplemented!()
    }

    async fn create_image(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateImage,
    ) -> types::CreateImageResponse {
        unimplemented!()
    }

    async fn create_image_variation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateImageVariation,
    ) -> types::CreateImageVariationResponse {
        unimplemented!()
    }

    async fn create_live(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateLive,
    ) -> types::CreateLiveResponse {
        unimplemented!()
    }

    async fn accept_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::AcceptLiveSession,
    ) -> types::AcceptLiveSessionResponse {
        unimplemented!()
    }

    async fn fork_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::ForkLiveSession,
    ) -> types::ForkLiveSessionResponse {
        unimplemented!()
    }

    async fn hangup_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
    ) -> types::HangupLiveSessionResponse {
        unimplemented!()
    }

    async fn refer_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::ReferLiveSession,
    ) -> types::ReferLiveSessionResponse {
        unimplemented!()
    }

    async fn reject_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::RejectLiveSession,
    ) -> types::RejectLiveSessionResponse {
        unimplemented!()
    }

    /// Return an empty model list for local clients exercising the generated router.
    async fn list_models(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::ListModelsHttpResponse {
        types::ListModelsHttpResponse::Status200Json {
            body: types::ListModelsResponse {
                object: types::ListModelsResponseObject::List,
                data: Vec::new(),
            },
        }
    }

    async fn delete_model(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _model: axum::extract::Path<String>,
    ) -> types::DeleteModelHttpResponse {
        unimplemented!()
    }

    async fn retrieve_model(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _model: axum::extract::Path<String>,
    ) -> types::RetrieveModelResponse {
        unimplemented!()
    }

    async fn create_moderation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateModeration,
    ) -> types::CreateModerationHttpResponse {
        unimplemented!()
    }

    async fn admin_api_keys_list(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::AdminApiKeysListQuery,
    ) -> types::AdminApiKeysListResponse {
        unimplemented!()
    }

    async fn admin_api_keys_create(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::AdminApiKeysCreate,
    ) -> types::AdminApiKeysCreateResponse {
        unimplemented!()
    }

    async fn admin_api_keys_delete(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _key_id: axum::extract::Path<String>,
    ) -> types::AdminApiKeysDeleteResponse {
        unimplemented!()
    }

    async fn admin_api_keys_get(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _key_id: axum::extract::Path<String>,
    ) -> types::AdminApiKeysGetResponse {
        unimplemented!()
    }

    async fn list_audit_logs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAuditLogsQuery,
    ) -> types::ListAuditLogsHttpResponse {
        unimplemented!()
    }

    async fn list_organization_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListOrganizationCertificatesQuery,
    ) -> types::ListOrganizationCertificatesResponse {
        unimplemented!()
    }

    async fn upload_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::UploadCertificate,
    ) -> types::UploadCertificateResponse {
        unimplemented!()
    }

    async fn activate_organization_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::ActivateOrganizationCertificates,
    ) -> types::ActivateOrganizationCertificatesResponse {
        unimplemented!()
    }

    async fn deactivate_organization_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::DeactivateOrganizationCertificates,
    ) -> types::DeactivateOrganizationCertificatesResponse {
        unimplemented!()
    }

    async fn delete_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _certificate_id: axum::extract::Path<String>,
    ) -> types::DeleteCertificateHttpResponse {
        unimplemented!()
    }

    async fn get_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _certificate_id: axum::extract::Path<String>,
        _query: types::GetCertificateQuery,
    ) -> types::GetCertificateResponse {
        unimplemented!()
    }

    async fn modify_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _certificate_id: axum::extract::Path<String>,
        _body: types::ModifyCertificate,
    ) -> types::ModifyCertificateResponse {
        unimplemented!()
    }

    async fn usage_costs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageCostsQuery,
    ) -> types::UsageCostsResponse {
        unimplemented!()
    }

    async fn retrieve_organization_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::RetrieveOrganizationDataRetentionResponse {
        unimplemented!()
    }

    async fn update_organization_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::UpdateOrganizationDataRetention,
    ) -> types::UpdateOrganizationDataRetentionResponse {
        unimplemented!()
    }

    async fn list_groups(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListGroupsQuery,
    ) -> types::ListGroupsResponse {
        unimplemented!()
    }

    async fn create_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateGroup,
    ) -> types::CreateGroupResponse {
        unimplemented!()
    }

    async fn delete_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
    ) -> types::DeleteGroupResponse {
        unimplemented!()
    }

    async fn retrieve_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
    ) -> types::RetrieveGroupResponse {
        unimplemented!()
    }

    async fn update_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _body: types::UpdateGroup,
    ) -> types::UpdateGroupResponse {
        unimplemented!()
    }

    async fn list_group_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _query: types::ListGroupRoleAssignmentsQuery,
    ) -> types::ListGroupRoleAssignmentsResponse {
        unimplemented!()
    }

    async fn assign_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _body: types::AssignGroupRole,
    ) -> types::AssignGroupRoleResponse {
        unimplemented!()
    }

    async fn unassign_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignGroupRolePath>,
    ) -> types::UnassignGroupRoleResponse {
        unimplemented!()
    }

    async fn retrieve_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveGroupRolePath>,
    ) -> types::RetrieveGroupRoleResponse {
        unimplemented!()
    }

    async fn list_group_users(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _query: types::ListGroupUsersQuery,
    ) -> types::ListGroupUsersResponse {
        unimplemented!()
    }

    async fn add_group_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _body: types::AddGroupUser,
    ) -> types::AddGroupUserResponse {
        unimplemented!()
    }

    async fn remove_group_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RemoveGroupUserPath>,
    ) -> types::RemoveGroupUserResponse {
        unimplemented!()
    }

    async fn retrieve_group_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveGroupUserPath>,
    ) -> types::RetrieveGroupUserResponse {
        unimplemented!()
    }

    async fn list_invites(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListInvitesQuery,
    ) -> types::ListInvitesResponse {
        unimplemented!()
    }

    async fn invite_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::InviteUser,
    ) -> types::InviteUserResponse {
        unimplemented!()
    }

    async fn delete_invite(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _invite_id: axum::extract::Path<String>,
    ) -> types::DeleteInviteResponse {
        unimplemented!()
    }

    async fn retrieve_invite(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _invite_id: axum::extract::Path<String>,
    ) -> types::RetrieveInviteResponse {
        unimplemented!()
    }

    async fn list_projects(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListProjectsQuery,
    ) -> types::ListProjectsResponse {
        unimplemented!()
    }

    async fn create_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateProject,
    ) -> types::CreateProjectResponse {
        unimplemented!()
    }

    async fn retrieve_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectResponse {
        unimplemented!()
    }

    async fn modify_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::ModifyProject,
    ) -> types::ModifyProjectResponse {
        unimplemented!()
    }

    async fn list_project_api_keys(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectApiKeysQuery,
    ) -> types::ListProjectApiKeysResponse {
        unimplemented!()
    }

    async fn delete_project_api_key(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectApiKeyPath>,
    ) -> types::DeleteProjectApiKeyResponse {
        unimplemented!()
    }

    async fn retrieve_project_api_key(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectApiKeyPath>,
    ) -> types::RetrieveProjectApiKeyResponse {
        unimplemented!()
    }

    async fn update_project_api_key(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectApiKeyPath>,
        _body: types::UpdateProjectApiKey,
    ) -> types::UpdateProjectApiKeyResponse {
        unimplemented!()
    }

    async fn archive_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::ArchiveProjectResponse {
        unimplemented!()
    }

    async fn list_project_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectCertificatesQuery,
    ) -> types::ListProjectCertificatesHttpResponse {
        unimplemented!()
    }

    async fn activate_project_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::ActivateProjectCertificates,
    ) -> types::ActivateProjectCertificatesResponse {
        unimplemented!()
    }

    async fn deactivate_project_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::DeactivateProjectCertificates,
    ) -> types::DeactivateProjectCertificatesResponse {
        unimplemented!()
    }

    async fn retrieve_project_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectDataRetentionResponse {
        unimplemented!()
    }

    async fn update_project_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::UpdateProjectDataRetention,
    ) -> types::UpdateProjectDataRetentionResponse {
        unimplemented!()
    }

    async fn list_project_groups(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectGroupsQuery,
    ) -> types::ListProjectGroupsResponse {
        unimplemented!()
    }

    async fn add_project_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::AddProjectGroup,
    ) -> types::AddProjectGroupResponse {
        unimplemented!()
    }

    async fn remove_project_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RemoveProjectGroupPath>,
    ) -> types::RemoveProjectGroupResponse {
        unimplemented!()
    }

    async fn retrieve_project_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectGroupPath>,
        _query: types::RetrieveProjectGroupQuery,
    ) -> types::RetrieveProjectGroupResponse {
        unimplemented!()
    }

    async fn retrieve_project_hosted_tool_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectHostedToolPermissionsResponse {
        unimplemented!()
    }

    async fn update_project_hosted_tool_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::UpdateProjectHostedToolPermissions,
    ) -> types::UpdateProjectHostedToolPermissionsResponse {
        unimplemented!()
    }

    async fn delete_project_model_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::DeleteProjectModelPermissionsResponse {
        unimplemented!()
    }

    async fn retrieve_project_model_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectModelPermissionsResponse {
        unimplemented!()
    }

    async fn update_project_model_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::UpdateProjectModelPermissions,
    ) -> types::UpdateProjectModelPermissionsResponse {
        unimplemented!()
    }

    async fn list_project_rate_limits(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectRateLimitsQuery,
    ) -> types::ListProjectRateLimitsResponse {
        unimplemented!()
    }

    async fn update_project_rate_limits(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectRateLimitsPath>,
        _body: types::UpdateProjectRateLimits,
    ) -> types::UpdateProjectRateLimitsResponse {
        unimplemented!()
    }

    async fn list_project_service_accounts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectServiceAccountsQuery,
    ) -> types::ListProjectServiceAccountsResponse {
        unimplemented!()
    }

    async fn create_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectServiceAccount,
    ) -> types::CreateProjectServiceAccountResponse {
        unimplemented!()
    }

    async fn delete_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectServiceAccountPath>,
    ) -> types::DeleteProjectServiceAccountResponse {
        unimplemented!()
    }

    async fn retrieve_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectServiceAccountPath>,
    ) -> types::RetrieveProjectServiceAccountResponse {
        unimplemented!()
    }

    async fn update_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectServiceAccountPath>,
        _body: types::UpdateProjectServiceAccount,
    ) -> types::UpdateProjectServiceAccountResponse {
        unimplemented!()
    }

    async fn list_project_spend_alerts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectSpendAlertsQuery,
    ) -> types::ListProjectSpendAlertsResponse {
        unimplemented!()
    }

    async fn create_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectSpendAlert,
    ) -> types::CreateProjectSpendAlertResponse {
        unimplemented!()
    }

    async fn delete_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectSpendAlertPath>,
    ) -> types::DeleteProjectSpendAlertResponse {
        unimplemented!()
    }

    async fn retrieve_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectSpendAlertPath>,
    ) -> types::RetrieveProjectSpendAlertResponse {
        unimplemented!()
    }

    async fn update_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectSpendAlertPath>,
        _body: types::UpdateProjectSpendAlert,
    ) -> types::UpdateProjectSpendAlertResponse {
        unimplemented!()
    }

    async fn list_project_users(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectUsersQuery,
    ) -> types::ListProjectUsersResponse {
        unimplemented!()
    }

    async fn create_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectUser,
    ) -> types::CreateProjectUserResponse {
        unimplemented!()
    }

    async fn delete_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectUserPath>,
    ) -> types::DeleteProjectUserResponse {
        unimplemented!()
    }

    async fn retrieve_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectUserPath>,
    ) -> types::RetrieveProjectUserResponse {
        unimplemented!()
    }

    async fn modify_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ModifyProjectUserPath>,
        _body: types::ModifyProjectUser,
    ) -> types::ModifyProjectUserResponse {
        unimplemented!()
    }

    async fn list_roles(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListRolesQuery,
    ) -> types::ListRolesResponse {
        unimplemented!()
    }

    async fn create_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRole,
    ) -> types::CreateRoleResponse {
        unimplemented!()
    }

    async fn delete_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _role_id: axum::extract::Path<String>,
    ) -> types::DeleteRoleResponse {
        unimplemented!()
    }

    async fn retrieve_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _role_id: axum::extract::Path<String>,
    ) -> types::RetrieveRoleResponse {
        unimplemented!()
    }

    async fn update_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _role_id: axum::extract::Path<String>,
        _body: types::UpdateRole,
    ) -> types::UpdateRoleResponse {
        unimplemented!()
    }

    async fn list_organization_spend_alerts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListOrganizationSpendAlertsQuery,
    ) -> types::ListOrganizationSpendAlertsResponse {
        unimplemented!()
    }

    async fn create_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateOrganizationSpendAlert,
    ) -> types::CreateOrganizationSpendAlertResponse {
        unimplemented!()
    }

    async fn delete_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _alert_id: axum::extract::Path<String>,
    ) -> types::DeleteOrganizationSpendAlertResponse {
        unimplemented!()
    }

    async fn retrieve_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _alert_id: axum::extract::Path<String>,
    ) -> types::RetrieveOrganizationSpendAlertResponse {
        unimplemented!()
    }

    async fn update_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _alert_id: axum::extract::Path<String>,
        _body: types::UpdateOrganizationSpendAlert,
    ) -> types::UpdateOrganizationSpendAlertResponse {
        unimplemented!()
    }

    async fn usage_audio_speeches(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageAudioSpeechesQuery,
    ) -> types::UsageAudioSpeechesResponse {
        unimplemented!()
    }

    async fn usage_audio_transcriptions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageAudioTranscriptionsQuery,
    ) -> types::UsageAudioTranscriptionsResponse {
        unimplemented!()
    }

    async fn usage_code_interpreter_sessions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageCodeInterpreterSessionsQuery,
    ) -> types::UsageCodeInterpreterSessionsResponse {
        unimplemented!()
    }

    async fn usage_completions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageCompletionsQuery,
    ) -> types::UsageCompletionsResponse {
        unimplemented!()
    }

    async fn usage_embeddings(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageEmbeddingsQuery,
    ) -> types::UsageEmbeddingsResponse {
        unimplemented!()
    }

    async fn usage_file_search_calls(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageFileSearchCallsQuery,
    ) -> types::UsageFileSearchCallsResponse {
        unimplemented!()
    }

    async fn usage_images(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageImagesQuery,
    ) -> types::UsageImagesResponse {
        unimplemented!()
    }

    async fn usage_moderations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageModerationsQuery,
    ) -> types::UsageModerationsResponse {
        unimplemented!()
    }

    async fn usage_vector_stores(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageVectorStoresQuery,
    ) -> types::UsageVectorStoresResponse {
        unimplemented!()
    }

    async fn usage_web_search_calls(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageWebSearchCallsQuery,
    ) -> types::UsageWebSearchCallsResponse {
        unimplemented!()
    }

    async fn list_users(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListUsersQuery,
    ) -> types::ListUsersResponse {
        unimplemented!()
    }

    async fn delete_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
    ) -> types::DeleteUserResponse {
        unimplemented!()
    }

    async fn retrieve_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
    ) -> types::RetrieveUserResponse {
        unimplemented!()
    }

    async fn modify_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
        _body: types::ModifyUser,
    ) -> types::ModifyUserResponse {
        unimplemented!()
    }

    async fn list_user_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
        _query: types::ListUserRoleAssignmentsQuery,
    ) -> types::ListUserRoleAssignmentsResponse {
        unimplemented!()
    }

    async fn assign_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
        _body: types::AssignUserRole,
    ) -> types::AssignUserRoleResponse {
        unimplemented!()
    }

    async fn unassign_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignUserRolePath>,
    ) -> types::UnassignUserRoleResponse {
        unimplemented!()
    }

    async fn retrieve_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveUserRolePath>,
    ) -> types::RetrieveUserRoleResponse {
        unimplemented!()
    }

    async fn list_project_group_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListProjectGroupRoleAssignmentsPath>,
        _query: types::ListProjectGroupRoleAssignmentsQuery,
    ) -> types::ListProjectGroupRoleAssignmentsResponse {
        unimplemented!()
    }

    async fn assign_project_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::AssignProjectGroupRolePath>,
        _body: types::AssignProjectGroupRole,
    ) -> types::AssignProjectGroupRoleResponse {
        unimplemented!()
    }

    async fn unassign_project_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignProjectGroupRolePath>,
    ) -> types::UnassignProjectGroupRoleResponse {
        unimplemented!()
    }

    async fn retrieve_project_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectGroupRolePath>,
    ) -> types::RetrieveProjectGroupRoleResponse {
        unimplemented!()
    }

    async fn list_project_roles(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectRolesQuery,
    ) -> types::ListProjectRolesResponse {
        unimplemented!()
    }

    async fn create_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectRole,
    ) -> types::CreateProjectRoleResponse {
        unimplemented!()
    }

    async fn delete_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectRolePath>,
    ) -> types::DeleteProjectRoleResponse {
        unimplemented!()
    }

    async fn retrieve_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectRolePath>,
    ) -> types::RetrieveProjectRoleResponse {
        unimplemented!()
    }

    async fn update_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectRolePath>,
        _body: types::UpdateProjectRole,
    ) -> types::UpdateProjectRoleResponse {
        unimplemented!()
    }

    async fn list_project_user_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListProjectUserRoleAssignmentsPath>,
        _query: types::ListProjectUserRoleAssignmentsQuery,
    ) -> types::ListProjectUserRoleAssignmentsResponse {
        unimplemented!()
    }

    async fn assign_project_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::AssignProjectUserRolePath>,
        _body: types::AssignProjectUserRole,
    ) -> types::AssignProjectUserRoleResponse {
        unimplemented!()
    }

    async fn unassign_project_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignProjectUserRolePath>,
    ) -> types::UnassignProjectUserRoleResponse {
        unimplemented!()
    }

    async fn retrieve_project_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectUserRolePath>,
    ) -> types::RetrieveProjectUserRoleResponse {
        unimplemented!()
    }

    async fn create_realtime_call_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeCallMultipart,
    ) -> types::CreateRealtimeCallMultipartResponse {
        unimplemented!()
    }

    async fn create_realtime_call_sdp(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeCallSdp,
    ) -> types::CreateRealtimeCallSdpResponse {
        unimplemented!()
    }

    async fn accept_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::AcceptRealtimeCall,
    ) -> types::AcceptRealtimeCallResponse {
        unimplemented!()
    }

    async fn hangup_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
    ) -> types::HangupRealtimeCallResponse {
        unimplemented!()
    }

    async fn refer_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::ReferRealtimeCall,
    ) -> types::ReferRealtimeCallResponse {
        unimplemented!()
    }

    async fn reject_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::RejectRealtimeCall,
    ) -> types::RejectRealtimeCallResponse {
        unimplemented!()
    }

    async fn create_realtime_client_secret(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeClientSecret,
    ) -> types::CreateRealtimeClientSecretResponse {
        unimplemented!()
    }

    async fn create_realtime_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeSession,
    ) -> Result<types::RealtimeSessionCreateResponse, StatusCode> {
        unimplemented!()
    }

    async fn create_realtime_transcription_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeTranscriptionSession,
    ) -> Result<types::RealtimeTranscriptionSessionCreateResponse, StatusCode> {
        unimplemented!()
    }

    async fn create_realtime_translation_client_secret(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeTranslationClientSecret,
    ) -> types::CreateRealtimeTranslationClientSecretResponse {
        unimplemented!()
    }

    async fn create_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateResponseRequestBody,
    ) -> types::CreateResponseResponse {
        unimplemented!()
    }

    async fn delete_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
    ) -> types::DeleteResponseResponse {
        unimplemented!()
    }

    async fn get_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::GetResponseQuery,
        _accept: types::Accept,
    ) -> types::GetResponseResponse {
        unimplemented!()
    }

    async fn cancel_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
    ) -> types::CancelResponseResponse {
        unimplemented!()
    }

    async fn list_input_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::ListInputItemsQuery,
    ) -> types::ListInputItemsResponse {
        unimplemented!()
    }

    async fn create_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateThread,
    ) -> types::CreateThreadResponse {
        unimplemented!()
    }

    async fn create_thread_and_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateThreadAndRun,
    ) -> types::CreateThreadAndRunResponse {
        unimplemented!()
    }

    async fn delete_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::DeleteThreadHttpResponse {
        unimplemented!()
    }

    async fn get_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::GetThreadResponse {
        unimplemented!()
    }

    async fn modify_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _body: types::ModifyThread,
    ) -> types::ModifyThreadResponse {
        unimplemented!()
    }

    async fn list_messages(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::ListMessagesQuery,
    ) -> types::ListMessagesHttpResponse {
        unimplemented!()
    }

    async fn create_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _body: types::CreateMessage,
    ) -> types::CreateMessageResponse {
        unimplemented!()
    }

    async fn delete_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteMessagePath>,
    ) -> types::DeleteMessageHttpResponse {
        unimplemented!()
    }

    async fn get_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetMessagePath>,
    ) -> types::GetMessageResponse {
        unimplemented!()
    }

    async fn modify_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ModifyMessagePath>,
        _body: types::ModifyMessage,
    ) -> types::ModifyMessageResponse {
        unimplemented!()
    }

    async fn list_runs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::ListRunsQuery,
    ) -> types::ListRunsHttpResponse {
        unimplemented!()
    }

    async fn create_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::CreateRunQuery,
        _accept: types::Accept,
        _body: types::CreateRun,
    ) -> types::CreateRunResponse {
        unimplemented!()
    }

    async fn get_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetRunPath>,
    ) -> types::GetRunResponse {
        unimplemented!()
    }

    async fn modify_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ModifyRunPath>,
        _body: types::ModifyRun,
    ) -> types::ModifyRunResponse {
        unimplemented!()
    }

    async fn cancel_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CancelRunPath>,
    ) -> types::CancelRunResponse {
        unimplemented!()
    }

    async fn list_run_steps(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListRunStepsPath>,
        _query: types::ListRunStepsQuery,
    ) -> types::ListRunStepsHttpResponse {
        unimplemented!()
    }

    async fn get_run_step(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetRunStepPath>,
        _query: types::GetRunStepQuery,
    ) -> types::GetRunStepResponse {
        unimplemented!()
    }

    async fn submit_tool_ouputs_to_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::SubmitToolOuputsToRunPath>,
        _accept: types::Accept,
        _body: types::SubmitToolOuputsToRun,
    ) -> types::SubmitToolOuputsToRunResponse {
        unimplemented!()
    }

    async fn create_upload(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateUpload,
    ) -> types::CreateUploadResponse {
        unimplemented!()
    }

    async fn cancel_upload(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _upload_id: axum::extract::Path<String>,
    ) -> types::CancelUploadResponse {
        unimplemented!()
    }

    async fn complete_upload(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _upload_id: axum::extract::Path<String>,
        _body: types::CompleteUpload,
    ) -> types::CompleteUploadResponse {
        unimplemented!()
    }

    async fn add_upload_part(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _upload_id: axum::extract::Path<String>,
        _body: types::AddUploadPart,
    ) -> types::AddUploadPartResponse {
        unimplemented!()
    }

    async fn list_vector_stores(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVectorStoresQuery,
    ) -> types::ListVectorStoresHttpResponse {
        unimplemented!()
    }

    async fn create_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVectorStore,
    ) -> types::CreateVectorStoreResponse {
        unimplemented!()
    }

    async fn delete_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
    ) -> types::DeleteVectorStoreHttpResponse {
        unimplemented!()
    }

    async fn get_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
    ) -> types::GetVectorStoreResponse {
        unimplemented!()
    }

    async fn modify_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::ModifyVectorStore,
    ) -> types::ModifyVectorStoreResponse {
        unimplemented!()
    }

    async fn create_vector_store_file_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::CreateVectorStoreFileBatch,
    ) -> types::CreateVectorStoreFileBatchResponse {
        unimplemented!()
    }

    async fn get_vector_store_file_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetVectorStoreFileBatchPath>,
    ) -> types::GetVectorStoreFileBatchResponse {
        unimplemented!()
    }

    async fn cancel_vector_store_file_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CancelVectorStoreFileBatchPath>,
    ) -> types::CancelVectorStoreFileBatchResponse {
        unimplemented!()
    }

    async fn list_files_in_vector_store_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListFilesInVectorStoreBatchPath>,
        _query: types::ListFilesInVectorStoreBatchQuery,
    ) -> types::ListFilesInVectorStoreBatchResponse {
        unimplemented!()
    }

    async fn list_vector_store_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _query: types::ListVectorStoreFilesQuery,
    ) -> types::ListVectorStoreFilesHttpResponse {
        unimplemented!()
    }

    async fn create_vector_store_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::CreateVectorStoreFile,
    ) -> types::CreateVectorStoreFileResponse {
        unimplemented!()
    }

    async fn delete_vector_store_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteVectorStoreFilePath>,
    ) -> types::DeleteVectorStoreFileHttpResponse {
        unimplemented!()
    }

    async fn get_vector_store_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetVectorStoreFilePath>,
    ) -> types::GetVectorStoreFileResponse {
        unimplemented!()
    }

    async fn update_vector_store_file_attributes(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateVectorStoreFileAttributesPath>,
        _body: types::UpdateVectorStoreFileAttributes,
    ) -> types::UpdateVectorStoreFileAttributesResponse {
        unimplemented!()
    }

    async fn retrieve_vector_store_file_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveVectorStoreFileContentPath>,
    ) -> types::RetrieveVectorStoreFileContentResponse {
        unimplemented!()
    }

    async fn search_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::SearchVectorStore,
    ) -> types::SearchVectorStoreResponse {
        unimplemented!()
    }

    async fn create_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateConversation,
    ) -> types::CreateConversationResponse {
        unimplemented!()
    }

    async fn delete_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
    ) -> types::DeleteConversationResponse {
        unimplemented!()
    }

    async fn get_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
    ) -> types::GetConversationResponse {
        unimplemented!()
    }

    async fn update_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
        _body: types::UpdateConversation,
    ) -> types::UpdateConversationResponse {
        unimplemented!()
    }

    async fn getsafetycase(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _id: axum::extract::Path<types::GetsafetycasePath>,
    ) -> types::GetsafetycaseResponse {
        unimplemented!()
    }

    async fn getprojectsafetyalert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _id: axum::extract::Path<types::GetprojectsafetyalertPath>,
    ) -> types::GetprojectsafetyalertResponse {
        unimplemented!()
    }

    async fn listtheexternalkeyconfigsregisteredontheuser_sorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListtheexternalkeyconfigsregisteredontheuserSorganizationQuery,
    ) -> Result<types::ListExternalKeysResource, StatusCode> {
        unimplemented!()
    }

    async fn addanexternalkeyconfigforanorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Addanexternalkeyconfigforanorganization,
    ) -> Result<types::ExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    async fn deleteanexternalkeyconfigfortheuser_sorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_key_id: axum::extract::Path<String>,
    ) -> Result<types::ExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    async fn retrieveanexternalkeyregistration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_key_id: axum::extract::Path<String>,
    ) -> Result<types::ExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    async fn validateanexternalkeyconfigfortheuser_sorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_key_id: axum::extract::Path<String>,
    ) -> Result<types::ValidateExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    async fn download_live_recording(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::DownloadLiveRecordingPath>,
        _accept: types::Accept,
    ) -> types::DownloadLiveRecordingResponse {
        unimplemented!()
    }

    async fn list_platformworkloadidentityproviders(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListPlatformworkloadidentityprovidersQuery,
    ) -> Result<types::PlatformProviderListResource, StatusCode> {
        unimplemented!()
    }

    async fn create_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreatePlatformworkloadidentityprovider,
    ) -> Result<types::PlatformProvider, StatusCode> {
        unimplemented!()
    }

    async fn delete_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::DeletePlatformworkloadidentityproviderPath,
        >,
    ) -> Result<types::PlatformProviderDeletedResource, StatusCode> {
        unimplemented!()
    }

    async fn retrieve_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::RetrievePlatformworkloadidentityproviderPath,
        >,
    ) -> Result<types::PlatformProvider, StatusCode> {
        unimplemented!()
    }

    async fn update_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::UpdatePlatformworkloadidentityproviderPath,
        >,
        _body: types::UpdatePlatformworkloadidentityprovider,
    ) -> Result<types::PlatformProvider, StatusCode> {
        unimplemented!()
    }

    async fn list_platformworkloadidentityfederationrules(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::ListPlatformworkloadidentityfederationrulesPath,
        >,
        _query: types::ListPlatformworkloadidentityfederationrulesQuery,
    ) -> Result<types::PlatformFederationRuleListResource, StatusCode> {
        unimplemented!()
    }

    async fn create_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::CreatePlatformworkloadidentityfederationrulePath,
        >,
        _body: types::CreatePlatformworkloadidentityfederationrule,
    ) -> Result<types::PlatformFederationRule, StatusCode> {
        unimplemented!()
    }

    async fn delete_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeletePlatformworkloadidentityfederationrulePath>,
    ) -> Result<types::PlatformFederationRuleDeletedResource, StatusCode> {
        unimplemented!()
    }

    async fn retrieve_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrievePlatformworkloadidentityfederationrulePath>,
    ) -> Result<types::PlatformFederationRule, StatusCode> {
        unimplemented!()
    }

    async fn update_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdatePlatformworkloadidentityfederationrulePath>,
        _body: types::UpdatePlatformworkloadidentityfederationrule,
    ) -> Result<types::PlatformFederationRule, StatusCode> {
        unimplemented!()
    }

    async fn organization_decisionsusage(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::OrganizationDecisionsusageQuery,
    ) -> types::OrganizationDecisionsusageResponse {
        unimplemented!()
    }

    async fn listexternalstorageconfigurations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListexternalstorageconfigurationsQuery,
    ) -> types::ListexternalstorageconfigurationsResponse {
        unimplemented!()
    }

    async fn createanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Createanexternalstorageconfiguration,
    ) -> types::CreateanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    async fn deleteanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_storage_id: axum::extract::Path<String>,
    ) -> types::DeleteanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    async fn getanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_storage_id: axum::extract::Path<String>,
    ) -> types::GetanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    async fn validateanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_storage_id: axum::extract::Path<String>,
    ) -> types::ValidateanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    async fn deleteorganizationspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::DeleteorganizationspendlimitResponse {
        unimplemented!()
    }

    async fn getorganizationspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::GetorganizationspendlimitResponse {
        unimplemented!()
    }

    async fn updateorganizationspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Updateorganizationspendlimit,
    ) -> types::UpdateorganizationspendlimitResponse {
        unimplemented!()
    }

    async fn deleteprojectspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::DeleteprojectspendlimitResponse {
        unimplemented!()
    }

    async fn getprojectspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::GetprojectspendlimitResponse {
        unimplemented!()
    }

    async fn updateprojectspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::Updateprojectspendlimit,
    ) -> types::UpdateprojectspendlimitResponse {
        unimplemented!()
    }

    async fn retrieveprojectservicetiersettings(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> Result<types::ProjectServiceTierSettingsResource, StatusCode> {
        unimplemented!()
    }

    async fn updateprojectservicetiersettings(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::Updateprojectservicetiersettings,
    ) -> Result<types::ProjectServiceTierSettingsResource, StatusCode> {
        unimplemented!()
    }

    async fn createan_ap_ikeyforaserviceaccount(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CreateanApIkeyforaserviceaccountPath>,
        _body: types::CreateanApIkeyforaserviceaccount,
    ) -> types::CreateanApIkeyforaserviceaccountResponse {
        unimplemented!()
    }

    async fn createcontentprovenancecheck(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Createcontentprovenancecheck,
    ) -> types::CreatecontentprovenancecheckResponse {
        unimplemented!()
    }

    async fn list_videos(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVideosQuery,
    ) -> types::ListVideosResponse {
        unimplemented!()
    }

    async fn create_video_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoMultipart,
    ) -> types::CreateVideoMultipartResponse {
        unimplemented!()
    }

    async fn create_video_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoJson,
    ) -> types::CreateVideoJsonResponse {
        unimplemented!()
    }

    async fn create_video_character(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoCharacter,
    ) -> types::CreateVideoCharacterResponse {
        unimplemented!()
    }

    async fn get_video_character(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _character_id: axum::extract::Path<String>,
    ) -> types::GetVideoCharacterResponse {
        unimplemented!()
    }

    async fn create_video_edit_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoEditMultipart,
    ) -> types::CreateVideoEditMultipartResponse {
        unimplemented!()
    }

    async fn create_video_edit_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoEditJson,
    ) -> types::CreateVideoEditJsonResponse {
        unimplemented!()
    }

    async fn create_video_extend_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoExtendMultipart,
    ) -> types::CreateVideoExtendMultipartResponse {
        unimplemented!()
    }

    async fn create_video_extend_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoExtendJson,
    ) -> types::CreateVideoExtendJsonResponse {
        unimplemented!()
    }

    async fn delete_video(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
    ) -> types::DeleteVideoResponse {
        unimplemented!()
    }

    async fn get_video(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
    ) -> types::GetVideoResponse {
        unimplemented!()
    }

    async fn retrieve_video_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
        _query: types::RetrieveVideoContentQuery,
        _accept: types::Accept,
    ) -> types::RetrieveVideoContentResponse {
        unimplemented!()
    }

    async fn create_video_remix_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
        _body: types::CreateVideoRemixMultipart,
    ) -> types::CreateVideoRemixMultipartResponse {
        unimplemented!()
    }

    async fn create_video_remix_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
        _body: types::CreateVideoRemixJson,
    ) -> types::CreateVideoRemixJsonResponse {
        unimplemented!()
    }

    async fn getinputtokencounts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Getinputtokencounts,
    ) -> types::GetinputtokencountsResponse {
        unimplemented!()
    }

    async fn compactconversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Compactconversation,
    ) -> types::CompactconversationResponse {
        unimplemented!()
    }

    async fn list_skills(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListSkillsQuery,
    ) -> types::ListSkillsResponse {
        unimplemented!()
    }

    async fn create_skill_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateSkillMultipart,
    ) -> types::CreateSkillMultipartResponse {
        unimplemented!()
    }

    async fn create_skill_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateSkillJson,
    ) -> types::CreateSkillJsonResponse {
        unimplemented!()
    }

    async fn delete_skill(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
    ) -> types::DeleteSkillResponse {
        unimplemented!()
    }

    async fn get_skill(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
    ) -> types::GetSkillResponse {
        unimplemented!()
    }

    async fn update_skill_default_version(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _body: types::UpdateSkillDefaultVersion,
    ) -> types::UpdateSkillDefaultVersionResponse {
        unimplemented!()
    }

    async fn get_skill_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _accept: types::Accept,
    ) -> types::GetSkillContentResponse {
        unimplemented!()
    }

    async fn list_skill_versions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _query: types::ListSkillVersionsQuery,
    ) -> types::ListSkillVersionsResponse {
        unimplemented!()
    }

    async fn create_skill_version_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _body: types::CreateSkillVersionMultipart,
    ) -> types::CreateSkillVersionMultipartResponse {
        unimplemented!()
    }

    async fn create_skill_version_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _body: types::CreateSkillVersionJson,
    ) -> types::CreateSkillVersionJsonResponse {
        unimplemented!()
    }

    async fn delete_skill_version(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteSkillVersionPath>,
    ) -> types::DeleteSkillVersionResponse {
        unimplemented!()
    }

    async fn get_skill_version(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetSkillVersionPath>,
    ) -> types::GetSkillVersionResponse {
        unimplemented!()
    }

    async fn get_skill_version_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetSkillVersionContentPath>,
        _accept: types::Accept,
    ) -> types::GetSkillVersionContentResponse {
        unimplemented!()
    }

    async fn cancel_chat_session_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
    ) -> types::CancelChatSessionMethodResponse {
        unimplemented!()
    }

    async fn create_chat_session_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateChatSessionMethod,
    ) -> types::CreateChatSessionMethodResponse {
        unimplemented!()
    }

    async fn list_thread_items_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::ListThreadItemsMethodQuery,
    ) -> types::ListThreadItemsMethodResponse {
        unimplemented!()
    }

    async fn delete_thread_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::DeleteThreadMethodResponse {
        unimplemented!()
    }

    async fn get_thread_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::GetThreadMethodResponse {
        unimplemented!()
    }

    async fn list_threads_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListThreadsMethodQuery,
    ) -> types::ListThreadsMethodResponse {
        unimplemented!()
    }

    async fn create_decision(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateDecision,
    ) -> Result<types::DecisionResponse, StatusCode> {
        unimplemented!()
    }

    async fn list_agent_automations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentAutomationsQuery,
    ) -> types::ListAgentAutomationsResponse {
        unimplemented!()
    }

    async fn create_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAgentAutomation,
    ) -> types::CreateAgentAutomationResponse {
        unimplemented!()
    }

    async fn delete_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::DeleteAgentAutomationPath>,
    ) -> types::DeleteAgentAutomationResponse {
        unimplemented!()
    }

    async fn get_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::GetAgentAutomationPath>,
    ) -> types::GetAgentAutomationResponse {
        unimplemented!()
    }

    async fn update_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::UpdateAgentAutomationPath>,
        _body: types::UpdateAgentAutomation,
    ) -> types::UpdateAgentAutomationResponse {
        unimplemented!()
    }

    async fn pause_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::PauseAgentAutomationPath>,
    ) -> types::PauseAgentAutomationResponse {
        unimplemented!()
    }

    async fn resume_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::ResumeAgentAutomationPath>,
    ) -> types::ResumeAgentAutomationResponse {
        unimplemented!()
    }

    async fn list_agent_automation_invocations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::ListAgentAutomationInvocationsPath>,
        _query: types::ListAgentAutomationInvocationsQuery,
    ) -> types::ListAgentAutomationInvocationsResponse {
        unimplemented!()
    }

    async fn create_agent_automation_invocation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::CreateAgentAutomationInvocationPath>,
    ) -> types::CreateAgentAutomationInvocationResponse {
        unimplemented!()
    }

    async fn get_agent_automation_invocation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetAgentAutomationInvocationPath>,
    ) -> types::GetAgentAutomationInvocationResponse {
        unimplemented!()
    }

    async fn list_agent_environments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentEnvironmentsQuery,
    ) -> types::ListAgentEnvironmentsResponse {
        unimplemented!()
    }

    async fn create_agent_environment(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::CreateAgentEnvironmentHeaders,
        _body: types::CreateAgentEnvironment,
    ) -> types::CreateAgentEnvironmentResponse {
        unimplemented!()
    }

    async fn retrieve_agent_environment(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_id: axum::extract::Path<types::RetrieveAgentEnvironmentPath>,
    ) -> types::RetrieveAgentEnvironmentResponse {
        unimplemented!()
    }

    async fn list_agent_environment_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_id: axum::extract::Path<types::ListAgentEnvironmentFilesPath>,
        _query: types::ListAgentEnvironmentFilesQuery,
    ) -> types::ListAgentEnvironmentFilesResponse {
        unimplemented!()
    }

    async fn create_agent_environment_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_id: axum::extract::Path<types::CreateAgentEnvironmentFilePath>,
        _body: types::CreateAgentEnvironmentFile,
    ) -> types::CreateAgentEnvironmentFileResponse {
        unimplemented!()
    }

    async fn list_agent_session_subagents(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionSubagentsPath>,
        _query: types::ListAgentSessionSubagentsQuery,
    ) -> types::ListAgentSessionSubagentsResponse {
        unimplemented!()
    }

    async fn retrieve_agent_session_subagent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionSubagentPath>,
    ) -> types::RetrieveAgentSessionSubagentResponse {
        unimplemented!()
    }

    async fn list_agent_session_subagent_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionSubagentItemsPath>,
        _query: types::ListAgentSessionSubagentItemsQuery,
    ) -> types::ListAgentSessionSubagentItemsResponse {
        unimplemented!()
    }

    async fn list_agent_session_subagent_turns(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionSubagentTurnsPath>,
        _query: types::ListAgentSessionSubagentTurnsQuery,
    ) -> types::ListAgentSessionSubagentTurnsResponse {
        unimplemented!()
    }

    async fn retrieve_agent_session_subagent_turn(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionSubagentTurnPath>,
    ) -> types::RetrieveAgentSessionSubagentTurnResponse {
        unimplemented!()
    }

    async fn list_agent_session_subagent_turn_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionSubagentTurnItemsPath>,
        _query: types::ListAgentSessionSubagentTurnItemsQuery,
    ) -> types::ListAgentSessionSubagentTurnItemsResponse {
        unimplemented!()
    }

    async fn list_agents(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentsQuery,
    ) -> types::ListAgentsResponse {
        unimplemented!()
    }

    async fn create_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAgent,
    ) -> types::CreateAgentResponse {
        unimplemented!()
    }

    async fn delete_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _agent_id: axum::extract::Path<types::DeleteAgentPath>,
    ) -> types::DeleteAgentResponse {
        unimplemented!()
    }

    async fn retrieve_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _agent_id: axum::extract::Path<types::RetrieveAgentPath>,
    ) -> types::RetrieveAgentResponse {
        unimplemented!()
    }

    async fn update_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _agent_id: axum::extract::Path<types::UpdateAgentPath>,
        _body: types::UpdateAgent,
    ) -> types::UpdateAgentResponse {
        unimplemented!()
    }

    async fn list_agent_environment_templates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentEnvironmentTemplatesQuery,
    ) -> types::ListAgentEnvironmentTemplatesResponse {
        unimplemented!()
    }

    async fn create_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAgentEnvironmentTemplate,
    ) -> types::CreateAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    async fn delete_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_template_id: axum::extract::Path<types::DeleteAgentEnvironmentTemplatePath>,
    ) -> types::DeleteAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    async fn retrieve_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_template_id: axum::extract::Path<types::RetrieveAgentEnvironmentTemplatePath>,
    ) -> types::RetrieveAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    async fn update_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_template_id: axum::extract::Path<types::UpdateAgentEnvironmentTemplatePath>,
        _body: types::UpdateAgentEnvironmentTemplate,
    ) -> types::UpdateAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    async fn list_agent_sessions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentSessionsQuery,
    ) -> types::ListAgentSessionsResponse {
        unimplemented!()
    }

    async fn create_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateAgentSession,
    ) -> types::CreateAgentSessionResponse {
        unimplemented!()
    }

    async fn delete_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::DeleteAgentSessionPath>,
    ) -> types::DeleteAgentSessionResponse {
        unimplemented!()
    }

    async fn retrieve_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::RetrieveAgentSessionPath>,
    ) -> types::RetrieveAgentSessionResponse {
        unimplemented!()
    }

    async fn update_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::UpdateAgentSessionPath>,
        _body: types::UpdateAgentSession,
    ) -> types::UpdateAgentSessionResponse {
        unimplemented!()
    }

    async fn list_agent_session_artifacts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionArtifactsPath>,
        _query: types::ListAgentSessionArtifactsQuery,
    ) -> types::ListAgentSessionArtifactsResponse {
        unimplemented!()
    }

    async fn delete_agent_session_artifact(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteAgentSessionArtifactPath>,
    ) -> types::DeleteAgentSessionArtifactResponse {
        unimplemented!()
    }

    async fn retrieve_agent_session_artifact(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionArtifactPath>,
    ) -> types::RetrieveAgentSessionArtifactResponse {
        unimplemented!()
    }

    async fn retrieve_agent_session_artifact_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionArtifactContentPath>,
        _accept: types::Accept,
    ) -> types::RetrieveAgentSessionArtifactContentResponse {
        unimplemented!()
    }

    async fn list_agent_session_events(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionEventsPath>,
        _query: types::ListAgentSessionEventsQuery,
        _accept: types::Accept,
    ) -> types::ListAgentSessionEventsResponse {
        unimplemented!()
    }

    async fn create_agent_session_events(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::CreateAgentSessionEventsPath>,
        _headers: types::CreateAgentSessionEventsHeaders,
        _body: types::CreateAgentSessionEvents,
    ) -> types::CreateAgentSessionEventsResponse {
        unimplemented!()
    }

    async fn list_agent_session_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionItemsPath>,
        _query: types::ListAgentSessionItemsQuery,
    ) -> types::ListAgentSessionItemsResponse {
        unimplemented!()
    }

    async fn list_agent_session_traces(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionTracesPath>,
        _query: types::ListAgentSessionTracesQuery,
    ) -> types::ListAgentSessionTracesResponse {
        unimplemented!()
    }

    async fn list_agent_session_turns(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionTurnsPath>,
        _query: types::ListAgentSessionTurnsQuery,
    ) -> types::ListAgentSessionTurnsResponse {
        unimplemented!()
    }

    async fn retrieve_agent_session_turn(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionTurnPath>,
    ) -> types::RetrieveAgentSessionTurnResponse {
        unimplemented!()
    }

    async fn list_agent_session_turn_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionTurnItemsPath>,
        _query: types::ListAgentSessionTurnItemsQuery,
    ) -> types::ListAgentSessionTurnItemsResponse {
        unimplemented!()
    }

    async fn list_vaults(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVaultsQuery,
    ) -> types::ListVaultsResponse {
        unimplemented!()
    }

    async fn create_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVault,
    ) -> types::CreateVaultResponse {
        unimplemented!()
    }

    async fn delete_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::DeleteVaultPath>,
    ) -> types::DeleteVaultResponse {
        unimplemented!()
    }

    async fn retrieve_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::RetrieveVaultPath>,
    ) -> types::RetrieveVaultResponse {
        unimplemented!()
    }

    async fn update_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::UpdateVaultPath>,
        _body: types::UpdateVault,
    ) -> types::UpdateVaultResponse {
        unimplemented!()
    }

    async fn list_vault_credentials(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::ListVaultCredentialsPath>,
        _query: types::ListVaultCredentialsQuery,
    ) -> types::ListVaultCredentialsResponse {
        unimplemented!()
    }

    async fn create_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::CreateVaultCredentialPath>,
        _body: types::CreateVaultCredential,
    ) -> types::CreateVaultCredentialResponse {
        unimplemented!()
    }

    async fn delete_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteVaultCredentialPath>,
    ) -> types::DeleteVaultCredentialResponse {
        unimplemented!()
    }

    async fn retrieve_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveVaultCredentialPath>,
    ) -> types::RetrieveVaultCredentialResponse {
        unimplemented!()
    }

    async fn rotate_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RotateVaultCredentialPath>,
        _body: types::RotateVaultCredential,
    ) -> types::RotateVaultCredentialResponse {
        unimplemented!()
    }

    async fn list_webhook_endpoints(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListWebhookEndpointsQuery,
    ) -> types::ListWebhookEndpointsResponse {
        unimplemented!()
    }

    async fn create_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateWebhookEndpoint,
    ) -> types::CreateWebhookEndpointResponse {
        unimplemented!()
    }

    async fn delete_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
    ) -> types::DeleteWebhookEndpointResponse {
        unimplemented!()
    }

    async fn retrieve_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
    ) -> types::RetrieveWebhookEndpointResponse {
        unimplemented!()
    }

    async fn update_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
        _body: types::UpdateWebhookEndpoint,
    ) -> types::UpdateWebhookEndpointResponse {
        unimplemented!()
    }

    async fn rotate_webhook_endpoint_signing_secret(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
        _body: types::RotateWebhookEndpointSigningSecret,
    ) -> types::RotateWebhookEndpointSigningSecretResponse {
        unimplemented!()
    }

    async fn test_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
        _body: types::TestWebhookEndpoint,
    ) -> types::TestWebhookEndpointResponse {
        unimplemented!()
    }

    async fn list_webhook_event_types(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::ListWebhookEventTypesResponse {
        unimplemented!()
    }

    async fn beta_create_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::BetaCreateResponseHeaders,
        _accept: types::Accept,
        _body: types::BetaCreateResponseRequestBody,
    ) -> types::BetaCreateResponseResponse {
        unimplemented!()
    }

    async fn beta_delete_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _headers: types::BetaDeleteResponseHeaders,
    ) -> types::BetaDeleteResponseResponse {
        unimplemented!()
    }

    async fn beta_get_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::BetaGetResponseQuery,
        _headers: types::BetaGetResponseHeaders,
        _accept: types::Accept,
    ) -> types::BetaGetResponseResponse {
        unimplemented!()
    }

    async fn beta_cancel_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _headers: types::BetaCancelResponseHeaders,
    ) -> types::BetaCancelResponseResponse {
        unimplemented!()
    }

    async fn beta_compactconversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::BetaCompactconversationHeaders,
        _body: types::BetaCompactconversation,
    ) -> types::BetaCompactconversationResponse {
        unimplemented!()
    }

    async fn beta_list_input_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::BetaListInputItemsQuery,
        _headers: types::BetaListInputItemsHeaders,
    ) -> types::BetaListInputItemsResponse {
        unimplemented!()
    }

    async fn beta_getinputtokencounts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::BetaGetinputtokencountsHeaders,
        _body: types::BetaGetinputtokencounts,
    ) -> types::BetaGetinputtokencountsResponse {
        unimplemented!()
    }
}

/// Accept the fixed bearer token for this local example.
async fn authorize(
    _: (),
    required: Vec<types::CredentialRequirement>,
) -> Result<(), types::AuthorizationError> {
    if required.iter().all(|requirement| {
        matches!(&requirement.credential, types::Credential::Bearer(token) if token == DEMO_TOKEN)
    }) {
        Ok(())
    } else {
        Err(types::AuthorizationError::Unauthorized)
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3004").await?;
    axum::serve(listener, open_ai_api::router::<Stub>((), authorize)).await
}

#[cfg(test)]
mod tests {
    use super::{
        DEMO_TOKEN, Stub, authorize, open_ai_api,
        types::{CreateVoiceMultipart, CreateVoiceMultipartTypeValue},
    };
    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{
            Method, Request, StatusCode,
            header::{AUTHORIZATION, CONTENT_TYPE},
        },
        routing::post,
    };
    use mime::MULTIPART_FORM_DATA;
    use serde_json::{Value, from_slice, json};
    use tower::ServiceExt;

    // Scenario: Request GET /models without credentials and then with the demo bearer token.
    // Guarantees: The unauthenticated request returns 401. The authorized handler returns 200 and an empty model list.
    #[tokio::test]
    async fn serves_the_model_list_after_authorization() {
        let app = open_ai_api::router::<Stub>((), authorize);
        let request = Request::builder()
            .method(Method::GET)
            .uri("/models")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let request = Request::builder()
            .method(Method::GET)
            .uri("/models")
            .header(AUTHORIZATION, format!("Bearer {DEMO_TOKEN}"))
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(
            from_slice::<Value>(&body).unwrap(),
            json!({"object": "list", "data": []})
        );
    }

    // Scenario: Send a multipart voice prompt through a test route that uses the generated extractor.
    // Guarantees: The handler receives the prompt variant, name, and prompt text and returns 204.
    #[tokio::test]
    async fn passes_a_multipart_voice_prompt_to_the_handler() {
        let app = Router::new().route(
            "/audio/voices",
            post(|voice: CreateVoiceMultipart| async move {
                assert_eq!(voice.type_, Some(CreateVoiceMultipartTypeValue::Prompt));
                assert_eq!(voice.name, "Demo voice");
                assert_eq!(voice.prompt.as_deref(), Some("Speak clearly and warmly."));
                StatusCode::NO_CONTENT
            }),
        );
        let request = Request::builder()
            .method(Method::POST)
            .uri("/audio/voices")
            .header(CONTENT_TYPE, format!("{MULTIPART_FORM_DATA}; boundary=voice-test"))
            .body(Body::from(concat!(
                "--voice-test\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nprompt\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nDemo voice\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"prompt\"\r\n\r\n",
                "Speak clearly and warmly.\r\n--voice-test--\r\n",
            )))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    // Scenario: Send an authorized multipart voice prompt without a name to the generated router.
    // Guarantees: The body extractor returns 400 before the voice handler runs.
    #[tokio::test]
    async fn rejects_a_multipart_voice_without_a_name() {
        let app = open_ai_api::router::<Stub>((), authorize);
        let request = Request::builder()
            .method(Method::POST)
            .uri("/audio/voices")
            .header(AUTHORIZATION, format!("Bearer {DEMO_TOKEN}"))
            .header(
                CONTENT_TYPE,
                format!("{MULTIPART_FORM_DATA}; boundary=voice-test"),
            )
            .body(Body::from(concat!(
                "--voice-test\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nprompt\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"prompt\"\r\n\r\n",
                "Speak clearly.\r\n--voice-test--\r\n",
            )))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    // Scenario: Send a multipart request with type=prompt and a consent ID in place of a prompt.
    // Guarantees: The expected rejection is 400 once the extractor enforces the prompt variant's required fields.
    #[tokio::test]
    #[ignore = "the imported multipart model makes prompt optional across variants"]
    async fn rejects_a_voice_prompt_with_consent_instead_of_a_prompt() {
        let app = Router::new().route(
            "/audio/voices",
            post(|_: CreateVoiceMultipart| async { StatusCode::NO_CONTENT }),
        );
        let request = Request::builder()
            .method(Method::POST)
            .uri("/audio/voices")
            .header(CONTENT_TYPE, format!("{MULTIPART_FORM_DATA}; boundary=voice-test"))
            .body(Body::from(concat!(
                "--voice-test\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nprompt\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nDemo voice\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"consent\"\r\n\r\ncons_123\r\n",
                "--voice-test--\r\n",
            )))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn discriminated_unions_dispatch_on_their_tag() {
        use super::open_ai_api::types::ChatCompletionRequestAssistantMessageContentPart as Part;

        let text: Part = serde_json::from_str(r#"{"type":"text","text":"hi"}"#).unwrap();
        assert!(matches!(
            text,
            Part::ChatCompletionRequestMessageContentPartText(_)
        ));
        let refusal: Part = serde_json::from_str(r#"{"type":"refusal","refusal":"no"}"#).unwrap();
        assert!(matches!(
            refusal,
            Part::ChatCompletionRequestMessageContentPartRefusal(_)
        ));

        let unknown = serde_json::from_str::<Part>(r#"{"type":"audio"}"#).unwrap_err();
        assert!(
            unknown
                .to_string()
                .contains(r#"unknown value "audio" for discriminator type"#)
        );
        let missing = serde_json::from_str::<Part>(r#"{"text":"hi"}"#).unwrap_err();
        assert!(
            missing
                .to_string()
                .contains("missing string discriminator type")
        );
        // The selected variant reports its own failure instead of "matches no oneOf variant".
        let invalid = serde_json::from_str::<Part>(r#"{"type":"text"}"#).unwrap_err();
        assert!(invalid.to_string().contains("text"), "{invalid}");
        assert!(!invalid.to_string().contains("oneOf"));
    }
}
